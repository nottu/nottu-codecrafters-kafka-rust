use bytes::{BufMut, Bytes, BytesMut};

pub struct Message {
    // A 32-bit signed integer. It specifies the size of the header and body.
    message_size: usize,
    header: Header,
}

#[repr(C)]
struct Header {
    correlation_id: i32,
}

trait PutHeader {
    fn put_header(&mut self, header: &Header);
}

impl PutHeader for BytesMut {
    fn put_header(&mut self, header: &Header) {
        self.put_i32(header.correlation_id); // writes as big-endian by default
    }
}

impl Message {
    pub fn new() -> Self {
        let header = Header { correlation_id: 7 };
        Self {
            message_size: Header::size(),
            header,
        }
    }
    pub fn serialize(&self) -> Bytes {
        debug_assert!(self.message_size <= i32::MAX as usize);
        let mut bytes = BytesMut::with_capacity(4 + self.message_size);

        let message_size = self.message_size as i32; // Truncate if val > u32::MAX
        bytes.put_i32(message_size);
        bytes.put_header(&self.header);

        bytes.freeze()
    }
}

impl Header {
    fn size() -> usize {
        std::mem::size_of::<Self>()
    }
}
