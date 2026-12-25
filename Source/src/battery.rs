use super::*;
use windows_sys::Win32::Devices::{DeviceAndDriverInstallation::*, Properties::*};
#[cfg(test)]
pub fn level(path: &std::path::Path) -> Option<u8> {
    let info: serde_json::Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let id = info["InstanceId"].as_str()?;
    level_id(id)
}
fn level_id(id:&str)->Option<u8>{
    if !quarbor::supported(id) {return None;}
    let (mut node, mut parent, mut len, mut kind, mut value) = (0, 0, 1, 0, 0u8);
    let key = DEVPROPKEY {
        fmtid: windows_sys::core::GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
        pid: 2,
    };
    unsafe {
        if CM_Locate_DevNodeW(&mut node, w(id).as_ptr(), 0) != 0
            || CM_Get_Parent(&mut parent, node, 0) != 0
            || CM_Get_DevNode_PropertyW(parent, &key, &mut kind, &mut value, &mut len, 0) != 0
        {
            return None;
        }
    }
    (kind == DEVPROP_TYPE_BYTE && len == 1 && value <= 100).then_some(value)
}
impl App {
    pub(super) unsafe fn battery_update(&mut self) {
        let next = if self.direct {
            self.remote_ids.get(self.remote_slot).and_then(|id|level_id(id))
        } else {
            None
        };
        if let Some(n) = next {
            if n > 20 {
                self.low_warned = false;
            }
            if n <= 20 && !self.low_warned && !self.prefs.quiet_battery {
                let mut balloon = self.tip;
                balloon.uFlags = NIF_INFO;
                balloon.dwInfoFlags = NIIF_WARNING;
                let title = w("小米遥控器电量低");
                let msg = w(&format!("剩余 {n}%，请准备更换电池。"));
                balloon.szInfoTitle[..title.len()].copy_from_slice(&title);
                balloon.szInfo[..msg.len()].copy_from_slice(&msg);
                self.low_warned = Shell_NotifyIconW(NIM_MODIFY, &balloon) != 0;
            }
        }
        view::osd::set_battery(next);
        if self.battery != next {
            self.battery = next;
            self.update_tip();
            view::update(self);
        }
    }
}
#[test]
fn device_level() {
    println!(
        "Windows remote battery {:?}",
        level(std::path::Path::new("便携版/直连版/remote.json"))
    );
    assert_eq!(level(std::path::Path::new("missing-remote.json")), None);
}
