use super::{SmsProvider, message::Message};
use std::fs::File;
use std::io::{BufRead, BufReader};

use log::{debug, info, warn, error};

pub struct DummySmsProvider {
    filename: String,
}

impl DummySmsProvider {
    pub fn new(filename: &str) -> Result<Self, String> {
        Ok(DummySmsProvider { filename: filename.into() })
    }
}

impl SmsProvider for DummySmsProvider {
    fn send_sms(&self, receiver: &str, content: &str) -> Result<(), String> {
        debug!("Sending SMS to stdout");
        println!("Sending SMS to {}: {}", receiver, content);
        Ok(())
    }

    fn receive_sms(&self) -> Result<Vec<Message>, String> {
        debug!("Opening SMS file: {}", self.filename);

        let file = File::open(&self.filename).map_err(|e| e.to_string())?;
        let reader = BufReader::new(&file);
        let mut messages = Vec::new();
        let mut lines = reader.lines();
        
        while let Some(line) = lines.next() {
            let header_line = line.map_err(|e| e.to_string())?;
            
            if header_line.starts_with("+CMGL:") {
                if let Some(content_line) = lines.next() {
                    let content = content_line.map_err(|e| e.to_string())?;
                    
                    let mut parser = super::message::MessageParser::new();
                    let combined = format!("{}\n{}", header_line, content);
                    
                    match parser.parse_once(combined.as_bytes()) {
                        Ok(message) => {
                            debug!("Parsed message: ID={}, Content preview: {}...", 
                                   message.get_id(), 
                                   message.get_content().chars().take(20).collect::<String>());
                            messages.push(message);
                        },
                        Err(e) => {
                            warn!("Failed to parse message: {}", e);
                        }
                    }
                }
            }
        }

        info!("Received {} messages", messages.len());
        Ok(messages)
    }
}
