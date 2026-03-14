#[derive(Debug)]
pub enum ErrorLog {
    InvalidFormat,
    UnknownLevel(String),
}

#[derive(Debug)]
pub struct Log {
    pub level: String,
    pub message: String,
}

impl Log {
    pub fn parse_log(line: &str) -> Result<Log, ErrorLog> {
        let (level, message)=  line.split_once(": ").ok_or(ErrorLog::InvalidFormat)?;

        Ok(Log {
            level: level.to_string(),
            message: message.to_string(),
        })
    }
}
