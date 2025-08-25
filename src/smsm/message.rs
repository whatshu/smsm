use chrono::{FixedOffset, DateTime, NaiveDateTime, NaiveDate};
use regex::Regex;
use std::io::{Error, ErrorKind};

pub struct Message {
    id: u32,
    state: String,
    sender: String,
    tag: String,
    time: DateTime<FixedOffset>,
    content: String,
}

pub struct MessageParser {
    buffer: Vec<u8>,
}

impl Message {
    pub fn new(id: u32, state: String, sender: String, tag: String, time: DateTime<FixedOffset>, content: String) -> Self {
        Message {
            id,
            state,
            sender,
            tag,
            time,
            content,
        }
    }

    pub fn dump(&self) -> String {
        format!(
            "Message ID: {}, State: {}, Sender: {}, Tag: {}, Time: {}, Content: {}",
            self.id, self.state, self.sender, self.tag, self.time.format("%Y-%m-%d %H:%M:%S"), self.content
        )
    }

    pub fn get_id(&self) -> u32 { self.id }
    pub fn get_state(&self) -> &str { &self.state }
    pub fn get_sender(&self) -> &str { &self.sender }
    pub fn get_tag(&self) -> &str { &self.tag }
    pub fn get_time(&self) -> &DateTime<FixedOffset> { &self.time }
    pub fn get_content(&self) -> &str { &self.content }
}

impl MessageParser {
    pub fn new() -> Self {
        MessageParser { buffer: Vec::new() }
    }

    pub fn parse_cmgl_line(line: &str) -> Result<(u32, String, String, String, DateTime<FixedOffset>), Error> {
        let re = Regex::new(r#"\+CMGL:\s*(\d+),"([^"]+)","([^"]*)"[^"]*,"([^"]+)""#)
            .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
        
        if let Some(captures) = re.captures(line) {
            let id = captures[1].parse::<u32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let state = captures[2].to_string();
            let sender = captures[3].to_string();
            let datetime_str = captures[4].to_string();
            
            let time = Self::parse_datetime(&datetime_str)?;
            
            Ok((id, state, sender, datetime_str, time))
        } else {
            Err(Error::new(ErrorKind::InvalidData, "Invalid CMGL format"))
        }
    }

    fn parse_datetime(datetime_str: &str) -> Result<DateTime<FixedOffset>, Error> {
        let re = Regex::new(r"(\d{2})/(\d{2})/(\d{2}),(\d{2}):(\d{2}):(\d{2})\+(\d{2})")
            .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
        
        if let Some(captures) = re.captures(datetime_str) {
            let year = 2000 + captures[3].parse::<i32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let month = captures[2].parse::<u32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let day = captures[1].parse::<u32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let hour = captures[4].parse::<u32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let minute = captures[5].parse::<u32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let second = captures[6].parse::<u32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let tz_offset = captures[7].parse::<i32>()
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;

            let naive_date = NaiveDate::from_ymd_opt(year, month, day)
                .ok_or_else(|| Error::new(ErrorKind::InvalidData, "Invalid date"))?;
            let naive_dt = naive_date.and_hms_opt(hour, minute, second)
                .ok_or_else(|| Error::new(ErrorKind::InvalidData, "Invalid datetime"))?;
            
            let offset = FixedOffset::east_opt(tz_offset * 15 * 60)
                .ok_or_else(|| Error::new(ErrorKind::InvalidData, "Invalid timezone offset"))?;
            
            Ok(DateTime::from_naive_utc_and_offset(naive_dt - offset, offset))
        } else {
            Err(Error::new(ErrorKind::InvalidData, "Invalid datetime format"))
        }
    }

    pub fn decode_ucs2_hex(hex_str: &str) -> Result<String, Error> {
        let clean_hex = hex_str.chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect::<String>();
        
        if clean_hex.len() % 4 != 0 {
            return Err(Error::new(ErrorKind::InvalidData, "Invalid UCS2 hex length"));
        }

        let mut result = String::new();
        for chunk in clean_hex.as_bytes().chunks(4) {
            let hex_chunk = std::str::from_utf8(chunk)
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            let code_point = u16::from_str_radix(hex_chunk, 16)
                .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            
            if let Some(ch) = char::from_u32(code_point as u32) {
                result.push(ch);
            }
        }
        
        Ok(result)
    }

    pub fn parse_once(&mut self, input: &[u8]) -> Result<Message, Error> {
        self.buffer.extend_from_slice(input);
        
        let text = String::from_utf8_lossy(&self.buffer);
        let lines: Vec<&str> = text.lines().collect();
        
        if lines.len() < 2 {
            return Err(Error::new(ErrorKind::UnexpectedEof, "Incomplete message"));
        }

        let (id, state, sender, tag, time) = Self::parse_cmgl_line(lines[0])?;
        let content = if lines.len() > 1 {
            Self::decode_ucs2_hex(lines[1])?
        } else {
            String::new()
        };

        self.buffer.clear();
        
        Ok(Message::new(id, state, sender, tag, time, content))
    }
}
