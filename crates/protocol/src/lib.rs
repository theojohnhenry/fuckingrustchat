#[derive(Debug, Clone, PartialEq, Eq)]

pub enum DecodeError {
    Empty,
    UnknownCommand,
    MissingPayload,
}

pub enum Message {
    Join { name: String },
    Chat { text: String },
}

impl Message {
    pub fn decode_line(line: &str) -> Result<Self, DecodeError> {
        //saves msgs based on the \n and \r characters as delimiters
        let line = line.trim_end_matches(['\r', '\n']);

        if line.is_empty() {
            return Err(DecodeError::Empty);
        }

        // splits the line into parts at the first space
        // so parts.next() = cmd (JOIN or CHAT msg enum)
        // parts.next() = rest of the line = payload. (name or msg)
        let mut parts = line.splitn(2, ' ');
        let cmd = parts.next().unwrap();
        let payload = parts.next();

        //checks validity of cmd and returns result<Message, DecodeError> to the function
        match cmd {
            "JOIN" => {
                let name = payload.ok_or(DecodeError::MissingPayload)?;
                Ok(Message::Join {
                    name: name.to_string(),
                })
            }
            "CHAT" => {
                let chat_text = payload.ok_or(DecodeError::MissingPayload)?;
                Ok(Message::Chat {
                    text: chat_text.to_string(),
                })
            }
            _ => Err(DecodeError::UnknownCommand),
        }
    }
}
