use crate::system_metrics::{
    CpuSnapshot, GpuAdapter, SystemError, aggregate_gpu_engine_usage, bytes_to_gb, encode_luid,
};
use std::mem::size_of;
use windows::Win32::Foundation::{ERROR_SUCCESS, FILETIME};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND, IDXGIAdapter1,
    IDXGIFactory1,
};
use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_FMT_LARGE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{PCWSTR, w};

/// Pembaca counter PDH persisten untuk utilisasi engine GPU.
pub struct GpuUsageSampler {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl GpuUsageSampler {
    /// Membuka query PDH untuk seluruh engine GPU dan mengambil baseline awal.
    pub fn new() -> Result<Self, SystemError> {
        let mut query = PDH_HQUERY::default();
        let status = unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) };
        if status != ERROR_SUCCESS.0 {
            return Err(SystemError::WindowsApi {
                function: "PdhOpenQueryW",
                code: status,
            });
        }

        let mut counter = PDH_HCOUNTER::default();
        let status = unsafe {
            PdhAddEnglishCounterW(
                query,
                w!("\\GPU Engine(*)\\Utilization Percentage"),
                0,
                &mut counter,
            )
        };
        if status != ERROR_SUCCESS.0 {
            unsafe { PdhCloseQuery(query) };
            return Err(SystemError::WindowsApi {
                function: "PdhAddEnglishCounterW",
                code: status,
            });
        }

        // Pengambilan awal dibutuhkan counter persentase PDH sebagai titik pembanding.
        let status = unsafe { PdhCollectQueryData(query) };
        if status != ERROR_SUCCESS.0 {
            unsafe { PdhCloseQuery(query) };
            return Err(SystemError::WindowsApi {
                function: "PdhCollectQueryData",
                code: status,
            });
        }

        Ok(Self { query, counter })
    }

    /// Mengambil persentase pemakaian GPU untuk adapter dengan LUID tertentu.
    pub fn sample(&mut self, luid: u64) -> Result<Option<f64>, SystemError> {
        let status = unsafe { PdhCollectQueryData(self.query) };
        if status != ERROR_SUCCESS.0 {
            return Err(SystemError::WindowsApi {
                function: "PdhCollectQueryData",
                code: status,
            });
        }

        let mut buffer_size = 0u32;
        let mut item_count = 0u32;
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut buffer_size,
                &mut item_count,
                None,
            )
        };
        if status != PDH_MORE_DATA && status != ERROR_SUCCESS.0 {
            return Err(SystemError::WindowsApi {
                function: "PdhGetFormattedCounterArrayW",
                code: status,
            });
        }
        if buffer_size == 0 || item_count == 0 {
            return Ok(None);
        }

        let item_size = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        let capacity = (buffer_size as usize).div_ceil(item_size);
        let mut buffer = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); capacity];
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut buffer_size,
                &mut item_count,
                Some(buffer.as_mut_ptr()),
            )
        };
        if status != ERROR_SUCCESS.0 {
            return Err(SystemError::WindowsApi {
                function: "PdhGetFormattedCounterArrayW",
                code: status,
            });
        }

        let items = &buffer[..item_count as usize];
        let mut parsed = Vec::with_capacity(items.len());
        for item in items {
            if item.szName.is_null() {
                continue;
            }
            let cstatus = item.FmtValue.CStatus;
            if cstatus != PDH_CSTATUS_VALID_DATA && cstatus != PDH_CSTATUS_NEW_DATA {
                continue;
            }
            let name = unsafe { item.szName.to_string() }.unwrap_or_default();
            let value = unsafe { item.FmtValue.Anonymous.doubleValue };
            parsed.push((name, value));
        }

        Ok(aggregate_gpu_engine_usage(
            parsed.iter().map(|(name, value)| (name.as_str(), *value)),
            luid,
        ))
    }
}

impl Drop for GpuUsageSampler {
    fn drop(&mut self) {
        if !self.query.is_invalid() {
            unsafe { PdhCloseQuery(self.query) };
        }
    }
}

/// Membaca snapshot waktu CPU sistem.
pub fn read_cpu_snapshot() -> Result<CpuSnapshot, SystemError> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.map_err(
        |error| SystemError::WindowsApi {
            function: "GetSystemTimes",
            code: error.code().0 as u32,
        },
    )?;

    Ok(CpuSnapshot {
        idle: filetime_to_u64(idle),
        kernel: filetime_to_u64(kernel),
        user: filetime_to_u64(user),
    })
}

/// Membaca pemakaian RAM saat ini dalam satuan gigabyte (GB).
pub fn read_ram_usage_gb() -> Result<Option<f64>, SystemError> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..MEMORYSTATUSEX::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut status) }.map_err(|error| SystemError::WindowsApi {
        function: "GlobalMemoryStatusEx",
        code: error.code().0 as u32,
    })?;

    let total = status.ullTotalPhys;
    let avail = status.ullAvailPhys;
    if total == 0 {
        return Ok(None);
    }
    let used = total.saturating_sub(avail);
    Ok(Some(bytes_to_gb(used)))
}

/// Mendaftar adapter GPU hardware (GPU 0, GPU 1, dst.) melalui DXGI.
pub fn list_gpu_adapters() -> Result<Vec<GpuAdapter>, SystemError> {
    let factory: IDXGIFactory1 =
        unsafe { CreateDXGIFactory1() }.map_err(|error| SystemError::WindowsApi {
            function: "CreateDXGIFactory1",
            code: error.code().0 as u32,
        })?;

    let mut adapters = Vec::new();
    let mut raw_index = 0u32;
    loop {
        let adapter: IDXGIAdapter1 = match unsafe { factory.EnumAdapters1(raw_index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => {
                return Err(SystemError::WindowsApi {
                    function: "EnumAdapters1",
                    code: error.code().0 as u32,
                });
            }
        };
        raw_index += 1;

        let desc = unsafe { adapter.GetDesc1() }.map_err(|error| SystemError::WindowsApi {
            function: "GetDesc1",
            code: error.code().0 as u32,
        })?;

        // Lewati adapter software seperti Microsoft Basic Render Driver.
        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }

        let name = utf16_null_terminated_to_string(&desc.Description);
        let luid = encode_luid(desc.AdapterLuid.HighPart, desc.AdapterLuid.LowPart);
        adapters.push(GpuAdapter {
            index: 0, // Will be updated after sorting
            original_index: adapters.len(),
            luid,
            name,
            dedicated_video_memory: desc.DedicatedVideoMemory as u64,
        });
    }

    // Urutkan adapter berdasarkan dedicated video memory menurun agar GPU diskrit
    // (yang biasanya memiliki VRAM terbesar) menjadi prioritas utama (indeks 0).
    adapters.sort_by_key(|a| std::cmp::Reverse(a.dedicated_video_memory));
    for (i, adapter) in adapters.iter_mut().enumerate() {
        adapter.index = i;
    }

    Ok(adapters)
}

/// Membaca pemakaian VRAM lokal (satuan GB) dari adapter GPU terpilih menggunakan PDH.
/// Menggunakan counter `\GPU Adapter Memory(*)\Dedicated Usage` yang merupakan sumber
/// data yang sama dengan Task Manager Windows. Instance name berformat
/// `luid_0x{high:08x}_0x{low:08x}_phys_0`.
pub fn read_gpu_vram_gb(selected_luid: Option<u64>) -> Result<Option<f64>, SystemError> {
    // Tentukan LUID target: yang dipilih user, atau GPU pertama dari daftar hardware.
    let target_luid = match selected_luid {
        Some(luid) => luid,
        None => match list_gpu_adapters() {
            Ok(adapters) => match adapters.into_iter().next() {
                Some(adapter) => adapter.luid,
                None => return Ok(None),
            },
            Err(_) => return Ok(None),
        },
    };

    let (high, low) = crate::system_metrics::decode_luid(target_luid);
    let luid_marker = format!("luid_0x{high:08x}_0x{low:08x}");

    let mut query = PDH_HQUERY::default();
    let status = unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) };
    if status != ERROR_SUCCESS.0 {
        return Err(SystemError::WindowsApi {
            function: "PdhOpenQueryW",
            code: status,
        });
    }

    let mut counter = PDH_HCOUNTER::default();
    let status = unsafe {
        PdhAddEnglishCounterW(
            query,
            w!("\\GPU Adapter Memory(*)\\Dedicated Usage"),
            0,
            &mut counter,
        )
    };
    if status != ERROR_SUCCESS.0 {
        unsafe { PdhCloseQuery(query) };
        return Err(SystemError::WindowsApi {
            function: "PdhAddEnglishCounterW",
            code: status,
        });
    }

    // Pengambilan awal dibutuhkan agar counter memiliki data.
    let status = unsafe { PdhCollectQueryData(query) };
    if status != ERROR_SUCCESS.0 {
        unsafe { PdhCloseQuery(query) };
        return Err(SystemError::WindowsApi {
            function: "PdhCollectQueryData",
            code: status,
        });
    }

    let mut buffer_size = 0u32;
    let mut item_count = 0u32;
    let status = unsafe {
        PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_LARGE,
            &mut buffer_size,
            &mut item_count,
            None,
        )
    };
    if status != PDH_MORE_DATA && status != ERROR_SUCCESS.0 {
        unsafe { PdhCloseQuery(query) };
        return Err(SystemError::WindowsApi {
            function: "PdhGetFormattedCounterArrayW",
            code: status,
        });
    }
    if buffer_size == 0 || item_count == 0 {
        unsafe { PdhCloseQuery(query) };
        return Ok(None);
    }

    let item_size = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let capacity = (buffer_size as usize).div_ceil(item_size);
    let mut buffer = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); capacity];
    let status = unsafe {
        PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_LARGE,
            &mut buffer_size,
            &mut item_count,
            Some(buffer.as_mut_ptr()),
        )
    };
    unsafe { PdhCloseQuery(query) };
    if status != ERROR_SUCCESS.0 {
        return Err(SystemError::WindowsApi {
            function: "PdhGetFormattedCounterArrayW",
            code: status,
        });
    }

    let items = &buffer[..item_count as usize];
    for item in items {
        if item.szName.is_null() {
            continue;
        }
        let cstatus = item.FmtValue.CStatus;
        if cstatus != PDH_CSTATUS_VALID_DATA && cstatus != PDH_CSTATUS_NEW_DATA {
            continue;
        }
        let name = unsafe { item.szName.to_string() }.unwrap_or_default();
        let lower = name.to_ascii_lowercase();
        if !lower.contains(&luid_marker) {
            continue;
        }
        let used_bytes = unsafe { item.FmtValue.Anonymous.largeValue } as u64;
        return Ok(Some(bytes_to_gb(used_bytes)));
    }

    // LUID target tidak ditemukan di counter PDH (misalnya GPU tidak aktif).
    Ok(None)
}

fn filetime_to_u64(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

fn utf16_null_terminated_to_string(buffer: &[u16]) -> String {
    let length = buffer
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
        .trim()
        .to_owned()
}
