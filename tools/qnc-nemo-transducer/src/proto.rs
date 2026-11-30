//! The little of protobuf an ONNX file needs: its fields walked, and fields written.

/// One field of a message: its number, its wire type and its bytes (the payload of a
/// length-delimited field, the raw bytes of any other).
pub struct Field<'a> {
    pub number: u32,
    pub wire: u8,
    pub bytes: &'a [u8],
    pub value: u64,
}

fn varint(bytes: &[u8], at: &mut usize) -> Result<u64, String> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *bytes.get(*at).ok_or("protobuf ends in a number")?;
        *at += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err("protobuf number too long".into())
}

/// The fields of `message`, in order.
pub fn fields(message: &[u8]) -> Result<Vec<Field<'_>>, String> {
    let mut at = 0;
    let mut found = Vec::new();
    while at < message.len() {
        let key = varint(message, &mut at)?;
        let (number, wire) = ((key >> 3) as u32, (key & 7) as u8);
        let (bytes, value) = match wire {
            0 => {
                let from = at;
                let value = varint(message, &mut at)?;
                (&message[from..at], value)
            }
            1 => {
                at += 8;
                (message.get(at - 8..at).ok_or("protobuf ends in a field")?, 0)
            }
            2 => {
                let length = varint(message, &mut at)? as usize;
                at += length;
                (message.get(at - length..at).ok_or("protobuf ends in a field")?, 0)
            }
            5 => {
                at += 4;
                (message.get(at - 4..at).ok_or("protobuf ends in a field")?, 0)
            }
            other => return Err(format!("protobuf wire type {other}")),
        };
        found.push(Field { number, wire, bytes, value });
    }
    Ok(found)
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A message being written.
#[derive(Default)]
pub struct Message(pub Vec<u8>);

impl Message {
    fn put_varint(&mut self, mut value: u64) {
        loop {
            let byte = (value & 0x7f) as u8;
            value >>= 7;
            if value == 0 {
                self.0.push(byte);
                return;
            }
            self.0.push(byte | 0x80);
        }
    }

    pub fn number(mut self, field: u32, value: u64) -> Self {
        self.put_varint(u64::from(field) << 3);
        self.put_varint(value);
        self
    }

    pub fn bytes(mut self, field: u32, bytes: &[u8]) -> Self {
        self.put_varint(u64::from(field) << 3 | 2);
        self.put_varint(bytes.len() as u64);
        self.0.extend_from_slice(bytes);
        self
    }

    pub fn string(self, field: u32, text: &str) -> Self {
        self.bytes(field, text.as_bytes())
    }

    pub fn message(self, field: u32, message: Message) -> Self {
        self.bytes(field, &message.0)
    }

    /// A field as it was read, written again unchanged.
    pub fn field(mut self, field: &Field<'_>) -> Self {
        self.put_varint(u64::from(field.number) << 3 | u64::from(field.wire));
        if field.wire == 2 {
            self.put_varint(field.bytes.len() as u64);
        }
        self.0.extend_from_slice(field.bytes);
        self
    }
}
