use bytes::{Buf, BufMut, Bytes, BytesMut};

#[derive(Debug, Clone, Copy)]
pub struct Message {
    // A 32-bit signed integer. It specifies the size of the header and body.
    message_size: i32,
    header: Header,
}

#[derive(Debug, Clone, Copy)]
enum Header {
    ResponseHeader(ResponseHeader),
    RequestHeader(RequestHeader),
}

// Request Header V2
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct RequestHeader {
    api_key: i16,
    api_version: i16,
    correlation_id: i32,
}

// Response Header V0
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct ResponseHeader {
    correlation_id: i32,
}

trait PutHeader {
    fn put_header(&mut self, header: &Header);
}

impl PutHeader for BytesMut {
    fn put_header(&mut self, header: &Header) {
        match header {
            Header::RequestHeader(header) => {
                self.put_i16(header.api_key);
                self.put_i16(header.api_version);
                self.put_i32(header.correlation_id); // writes as big-endian by default
            }
            Header::ResponseHeader(header) => {
                self.put_i32(header.correlation_id); // writes as big-endian by default
            }
        }
    }
}

trait GetHeader {
    fn get_request_header(&mut self) -> Header;
}

impl GetHeader for Bytes {
    fn get_request_header(&mut self) -> Header {
        let api_key = self.get_i16();
        let api_version = self.get_i16();
        let correlation_id = self.get_i32();

        Header::RequestHeader(RequestHeader {
            api_key,
            api_version,
            correlation_id,
        })
    }
}

impl Message {
    pub fn is_request(&self) -> bool {
        match self.header {
            Header::RequestHeader(_) => true,
            _ => false,
        }
    }

    pub fn as_bytes(&self) -> Bytes {
        // TODO: can message_size be negative?
        debug_assert!(self.message_size >= 0);
        let mut bytes = BytesMut::with_capacity(4 + self.message_size as usize);

        bytes.put_i32(self.message_size);
        bytes.put_header(&self.header);

        bytes.freeze()
    }

    /// Decodes a Request Message from bytes, this method internally
    /// advances the Bytes internal position
    ///
    /// TODO: Should we reset bytes or take ownership?
    pub fn request_from_bytes(bytes: &mut Bytes) -> Self {
        // we need atleast 4 bytes to read the header
        debug_assert!(bytes.len() > 4);
        let message_size = bytes.get_i32();

        // assert there's enough bytes for the header
        debug_assert!(message_size >= RequestHeader::size() as i32);
        let header = bytes.get_request_header();

        Self {
            message_size,
            header,
        }
    }

    pub fn response(request: &Message) -> Self {
        let Header::RequestHeader(request_header) = &request.header else {
            panic!("Not a Request");
        };

        let header = Header::ResponseHeader(ResponseHeader {
            correlation_id: request_header.correlation_id,
        });

        Self {
            message_size: ResponseHeader::size() as i32,
            header,
        }
    }
}

impl ResponseHeader {
    fn size() -> usize {
        std::mem::size_of::<Self>()
    }
}

impl RequestHeader {
    fn size() -> usize {
        std::mem::size_of::<Self>()
    }
}
