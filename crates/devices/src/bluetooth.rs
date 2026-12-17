//! What Windows knows about a Bluetooth device: whether it's connected, and its battery level.
//! Asks Windows only; nothing is sent to the device.
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::Properties::DEVPROPKEY;

const NAME: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14);
const CONNECTED: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 15);
const BATTERY: DEVPROPKEY = key(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5, 2);

const fn key(id: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY { fmtid: GUID::from_u128(id), pid }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connected {
    /// Unknown for a moment after connecting.
    pub battery: Option<u8>,
}

/// The connected device whose name starts with `name`, if there is one. One that's only paired,
/// or asleep, doesn't count.
pub fn connected(name: &str) -> Option<Connected> {
    let le: Vec<u16> = "BTHLE\0".encode_utf16().collect();
    unsafe {
        let set = SetupDiGetClassDevsW(null(), le.as_ptr(), null_mut(), DIGCF_ALLCLASSES | DIGCF_PRESENT);
        if set as isize == -1 {
            return None;
        }
        let mut found = None;
        for i in 0.. {
            let mut dev: SP_DEVINFO_DATA = zeroed();
            dev.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, i, &mut dev) == 0 {
                break;
            }
            let get = |key: &DEVPROPKEY| {
                let (mut b, mut kind, mut n) = ([0u8; 512], 0, 0);
                let ok = SetupDiGetDevicePropertyW(set, &dev, key, &mut kind, b.as_mut_ptr(), b.len() as u32, &mut n, 0);
                (ok != 0 && n > 0).then(|| b[..n as usize].to_vec())
            };
            let Some(called) = get(&NAME) else { continue };
            let called: Vec<u16> = called.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            if String::from_utf16_lossy(&called).starts_with(name) && get(&CONNECTED).is_some_and(|b| b[0] != 0) {
                found = Some(Connected { battery: get(&BATTERY).map(|b| b[0]).filter(|b| *b <= 100) });
                break;
            }
        }
        SetupDiDestroyDeviceInfoList(set);
        found
    }
}
