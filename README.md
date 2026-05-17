# Snifferust

Snifferust is a graphical visualization and packet capture tool that uses raw sockets to capture and display network packets with high performance virtualization hexadecimal display.

## Notes

***We only support Windows at the moment.***

## Features

- **Interactive UI**: A clean, table-based interface to view and analyze network packets.
- **Dynamic Updates**: Choose network interface in your machine to continuously capture packets and update the UI.
- **Built with GPUI**: Leverages the high-performance UI framework from the creators of the Zed editor.

## Getting Started

### Prerequisites

You will need the Rust toolchain installed.

### Running the App

Clone the repository and run the application using Cargo:

```bash
git clone https://github.com/HuaGu-Dragon/snifferust
cd snifferust
bash ./scripts/bootstrap
cargo run --release
```

## Development

- `src/socket.rs`: raw packet capture and socket handling use raw sockets.
- `src/table.rs`: UI rendering of the list of captured packets.
- `src/list.rs`: UI rendering of the raw packet data.

## Dependencies

- **gpui**: High-performance UI framework for Rust.
- **gpui-component**: UI components for the GPUI framework.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
