use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SerialPortInfo {
    pub name: String,
    pub description: String,
    pub serial_number: Option<String>,
}

pub fn serial_ports() -> Result<Vec<SerialPortInfo>, String> {
    let mut ports: Vec<_> = serialport::available_ports()
        .map_err(|error| format!("Cannot list serial ports: {error}"))?
        .into_iter()
        .map(|port| {
            let (description, serial_number) = match port.port_type {
                serialport::SerialPortType::UsbPort(usb) => {
                    let description = usb.product.or(usb.manufacturer).unwrap_or_else(|| {
                        format!("USB serial port ({:04X}:{:04X})", usb.vid, usb.pid)
                    });
                    (description, usb.serial_number)
                }
                serialport::SerialPortType::BluetoothPort => {
                    ("Bluetooth serial port".to_owned(), None)
                }
                _ => ("Serial port".to_owned(), None),
            };
            SerialPortInfo {
                name: port.port_name,
                description,
                serial_number,
            }
        })
        .collect();
    ports.sort_by(|left, right| left.name.cmp(&right.name));
    ports.dedup_by(|left, right| left.name == right.name);
    Ok(ports)
}

pub(crate) fn validate(port: &str) -> Result<(), String> {
    if serial_ports()?
        .iter()
        .any(|available| available.name == port)
    {
        Ok(())
    } else {
        Err(format!(
            "Serial port {port} is not connected. Select an available port and retry."
        ))
    }
}
