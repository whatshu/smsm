use serialport::SerialPort;
use super::{SmsProvider, message::{Message, MessageParser}};
use std::io::{Read, Write};
use std::time::Duration;
use log::{debug, info, warn, error};

pub struct Ec20SmsProvider {
    port: Box<dyn SerialPort>,
}

impl Ec20SmsProvider {
    pub fn new(port_name: &str, baud_rate: u32) -> Result<Self, String> {
        let port = serialport::new(port_name, baud_rate)
            .timeout(Duration::from_secs(10))
            .open()
            .map_err(|e| e.to_string())?;
        Ok(Ec20SmsProvider { port })
    }

    fn send_at_command(&mut self, command: &str) -> Result<String, String> {
        debug!("Sending AT command: {}", command);
        
        let full_command = format!("{}\r\n", command);
        self.port.write_all(full_command.as_bytes())
            .map_err(|e| e.to_string())?;

        let mut response = String::new();
        let mut buffer = [0u8; 1024];
        let mut total_read = 0;
        
        loop {
            match self.port.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    total_read += n;
                    response.push_str(&String::from_utf8_lossy(&buffer[..n]));
                    
                    if response.contains("OK") || response.contains("ERROR") || total_read > 4096 {
                        break;
                    }
                },
                Err(e) => return Err(e.to_string()),
            }
        }
        
        debug!("AT command response: {}", response.trim());
        Ok(response)
    }

    fn init_sms_text_mode(&mut self) -> Result<(), String> {
        self.send_at_command("AT+CMGF=1")?;
        self.send_at_command("AT+CSCS=\"UCS2\"")?;
        Ok(())
    }

    fn encode_to_ucs2(text: &str) -> String {
        text.encode_utf16()
            .map(|code| format!("{:04X}", code))
            .collect::<String>()
    }
}

impl SmsProvider for Ec20SmsProvider {
    fn send_sms(&self, receiver: &str, content: &str) -> Result<(), String> {
        let mut provider = Ec20SmsProvider {
            port: serialport::new("", 0)
                .timeout(Duration::from_secs(10))
                .open()
                .map_err(|e| e.to_string())?,
        };
        
        provider.init_sms_text_mode()?;
        
        let ucs2_content = Self::encode_to_ucs2(content);
        
        let set_recipient = format!("AT+CMGS=\"{}\"", receiver);
        provider.send_at_command(&set_recipient)?;
        
        let send_content = format!("{}\x1A", ucs2_content);
        provider.send_at_command(&send_content)?;
        
        info!("SMS sent to {} successfully", receiver);
        Ok(())
    }

    fn receive_sms(&self) -> Result<Vec<Message>, String> {
        let mut provider = Ec20SmsProvider {
            port: serialport::new("", 0)
                .timeout(Duration::from_secs(10))
                .open()
                .map_err(|e| e.to_string())?,
        };
        
        provider.init_sms_text_mode()?;
        
        let response = provider.send_at_command("AT+CMGL=\"ALL\"")?;
        let mut messages = Vec::new();
        let mut parser = MessageParser::new();
        
        let lines: Vec<&str> = response.lines().collect();
        let mut i = 0;
        
        while i < lines.len() {
            if lines[i].starts_with("+CMGL:") {
                if i + 1 < lines.len() {
                    let combined = format!("{}\n{}", lines[i], lines[i + 1]);
                    
                    match parser.parse_once(combined.as_bytes()) {
                        Ok(message) => {
                            debug!("Parsed SMS: ID={}, From={}", 
                                   message.get_id(), message.get_sender());
                            messages.push(message);
                        },
                        Err(e) => {
                            warn!("Failed to parse SMS: {}", e);
                        }
                    }
                    i += 2;
                } else {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        
        info!("Received {} SMS messages from EC20 module", messages.len());
        Ok(messages)
    }
}
