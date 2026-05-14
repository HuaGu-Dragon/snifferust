use std::net::IpAddr;

use gpui::SharedString;
use gpui_component::select::SelectItem;

#[derive(Clone)]
pub struct Interface {
    pub name: SharedString,
    pub addr: IpAddr,
}

impl SelectItem for Interface {
    type Value = Interface;

    fn title(&self) -> SharedString {
        format!("{}({})", self.name, self.addr).into()
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

pub fn get_ifaces() -> impl Iterator<Item = Interface> {
    if_addrs::get_if_addrs()
        .expect("failed to get interfaces")
        .into_iter()
        .filter_map(|iface| {
            if iface.is_loopback() || iface.is_link_local() {
                None
            } else {
                Some(Interface {
                    name: iface.name.into(),
                    addr: iface.addr.ip(),
                })
            }
        })
}
