use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures::channel::mpsc::UnboundedSender;
use futures::channel::oneshot;
use socket2::{Domain, Protocol, Socket, Type};

use crate::iface::Interface;
use crate::table::Data;

#[cfg(target_os = "windows")]
mod win {
    // Windows-specific control code that enables receive-all mode on a raw IPv4 socket.
    pub const SIO_RCVALL: u32 = 0x98000001;

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        pub fn WSAIoctl(
            s: std::os::windows::raw::SOCKET,
            dwIoControlCode: u32,
            lpvInBuffer: *const u8,
            cbInBuffer: u32,
            lpvOutBuffer: *mut u8,
            cbOutBuffer: u32,
            lpcbBytesReturned: *mut u32,
            lpOverlapped: *mut std::ffi::c_void,
            lpCompletionRoutine: *mut std::ffi::c_void,
        ) -> i32;
    }
}

pub fn capture(
    iface: Interface,
    sender: UnboundedSender<Data>,
    id: usize,
    cancel: oneshot::Receiver<()>,
) -> Result<JoinHandle<()>, &'static str> {
    let socket = create_socket(iface)?;

    Ok(std::thread::spawn(move || {
        capture_packet(id, socket, sender, cancel)
    }))
}

fn create_socket(iface: Interface) -> Result<Socket, &'static str> {
    let domain = match iface.addr {
        IpAddr::V4(_) => Domain::IPV4,
        IpAddr::V6(_) => return Err("Not support IPv6 yet"),
    };

    // Protocol 0 maps to IPPROTO_IP on Windows and is required for SIO_RCVALL.
    let socket = Socket::new(domain, Type::RAW, Some(Protocol::from(0)))
        .map_err(|_| "Failed to create socket, try running as administrator")?;

    // Bind to the selected interface address so the socket captures that adapter's traffic.
    let addr = SocketAddr::new(iface.addr, 0);
    socket
        .bind(&addr.into())
        .map_err(|_| "Failed to bind socket")?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::io::AsRawSocket;
        let raw_sock = socket.as_raw_socket() as std::os::windows::raw::SOCKET;
        let optval: u32 = 1; // RCVALL_ON
        let mut bytes_returned = 0;
        unsafe {
            // Put the raw socket into receive-all mode. Administrator privileges are required.
            let res = win::WSAIoctl(
                raw_sock,
                win::SIO_RCVALL,
                &optval as *const _ as *const u8,
                4,
                std::ptr::null_mut(),
                0,
                &mut bytes_returned,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if res != 0 {
                return Err("Failed to set RCVALL option");
            }
        }
    }

    socket
        // The timeout lets the loop periodically observe the cancellation channel.
        .set_read_timeout(Some(Duration::from_millis(100)))
        .map_err(|_| "Failed to set read timeout")?;

    Ok(socket)
}

pub fn capture_packet(
    mut id: usize,
    socket: Socket,
    sender: futures::channel::mpsc::UnboundedSender<Data>,
    mut cancel: oneshot::Receiver<()>,
) {
    let mut buf = [std::mem::MaybeUninit::uninit(); 65535];
    loop {
        // Stop quickly when the UI asks the capture thread to terminate.
        if let Ok(res) = cancel.try_recv()
            && res.is_some()
        {
            break;
        }

        match socket.recv(&mut buf) {
            Ok(len) => {
                if len == 0 {
                    break;
                }

                // recv initializes exactly len bytes in the MaybeUninit buffer.
                let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, len) };
                if bytes.len() < 20 {
                    continue;
                }

                let raw_data = bytes.to_vec();

                let version = bytes[0] >> 4;

                let src_ip_str;
                let dst_ip_str;
                let protocol;
                let total_length;
                let transport_offset;

                if version == 4 {
                    // IHL is measured in 32-bit words. IPv4 requires at least 5 words.
                    let ihl = (bytes[0] & 0x0F) as usize;
                    if ihl < 5 {
                        continue;
                    }
                    let ip_header_len = ihl * 4;
                    if bytes.len() < ip_header_len {
                        continue;
                    }
                    total_length = u16::from_be_bytes([bytes[2], bytes[3]]) as usize;
                    if total_length < ip_header_len || bytes.len() < total_length {
                        continue;
                    }
                    protocol = bytes[9];
                    let src_ip = Ipv4Addr::new(bytes[12], bytes[13], bytes[14], bytes[15]);
                    let dst_ip = Ipv4Addr::new(bytes[16], bytes[17], bytes[18], bytes[19]);
                    src_ip_str = src_ip.to_string();
                    dst_ip_str = dst_ip.to_string();
                    transport_offset = ip_header_len;
                } else {
                    continue;
                }

                let mut proto_name = format!("IP({})", protocol);
                let mut src_port = "-".to_string();
                let mut dst_port = "-".to_string();

                match protocol {
                    1 => {
                        proto_name = "ICMP".to_string();
                    }
                    6 => {
                        proto_name = "TCP".to_string();
                        if bytes.len() >= transport_offset + 4 {
                            src_port = u16::from_be_bytes([
                                bytes[transport_offset],
                                bytes[transport_offset + 1],
                            ])
                            .to_string();
                            dst_port = u16::from_be_bytes([
                                bytes[transport_offset + 2],
                                bytes[transport_offset + 3],
                            ])
                            .to_string();
                        }
                    }
                    17 => {
                        proto_name = "UDP".to_string();
                        if bytes.len() >= transport_offset + 4 {
                            src_port = u16::from_be_bytes([
                                bytes[transport_offset],
                                bytes[transport_offset + 1],
                            ])
                            .to_string();
                            dst_port = u16::from_be_bytes([
                                bytes[transport_offset + 2],
                                bytes[transport_offset + 3],
                            ])
                            .to_string();
                        }
                    }
                    _ => {}
                }

                let time = match SystemTime::now().duration_since(UNIX_EPOCH) {
                    Ok(n) => n.as_secs().to_string(),
                    Err(_) => "0".to_string(),
                };

                let data = Data {
                    id,
                    time,
                    source_ip: src_ip_str.clone(),
                    destination_ip: dst_ip_str.clone(),
                    protocol: proto_name,
                    source_port: src_port,
                    destination_port: dst_port,
                    length: total_length,
                    raw: raw_data,
                };

                if sender.unbounded_send(data).is_err() {
                    break;
                }
                id += 1;
            }
            Err(err) if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                continue;
            }
            Err(_) => break,
        }
    }
}
