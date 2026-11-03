use bytes::{Buf, BytesMut};

pub fn parse_resp_command(buf: &mut BytesMut) -> Result<Option<Vec<String>>, Box<dyn std::error::Error + Send + Sync>> {
    let mut cursor = 0;
    if buf.is_empty() {
        return Ok(None);
    }

    if buf[cursor] != b'*' {
        return Err("Expected RESP array (*)".into());
    }
    cursor += 1;

    let line_end = match find_crlf(buf, cursor) {
        Some(pos) => pos,
        None => return Ok(None),
    };

    let len_str = std::str::from_utf8(&buf[cursor..line_end])?;
    let num_elements: usize = len_str.parse()?;
    cursor = line_end + 2;

    let mut elements = Vec::with_capacity(num_elements);

    for _ in 0..num_elements {
        if cursor >= buf.len() {
            return Ok(None);
        }
        if buf[cursor] != b'$' {
            return Err("Expected bulk string ($)".into());
        }
        cursor += 1;

        let len_end = match find_crlf(buf, cursor) {
            Some(pos) => pos,
            None => return Ok(None),
        };

        let bulk_len: usize = std::str::from_utf8(&buf[cursor..len_end])?.parse()?;
        cursor = len_end + 2;

        if cursor + bulk_len + 2 > buf.len() {
            return Ok(None);
        }

        let val = std::str::from_utf8(&buf[cursor..cursor + bulk_len])?.to_string();
        cursor += bulk_len + 2;

        elements.push(val);
    }

    buf.advance(cursor);
    Ok(Some(elements))
}

fn find_crlf(buf: &BytesMut, start: usize) -> Option<usize> {
    for i in start..buf.len() - 1 {
        if buf[i] == b'\r' && buf[i + 1] == b'\n' {
            return Some(i);
        }
    }
    None
}