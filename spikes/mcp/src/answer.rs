//! What `ping` answers with.

const END: &str = "\nEND";

/// The text alone, or, when more bytes are asked for than it has, the text, numbered lines and
/// `END`, exactly that long. The numbers show where an answer was cut off.
pub fn answer(text: &str, bytes: usize) -> String {
    let room = bytes.saturating_sub(text.len());
    let end = &END[..room.min(END.len())];
    let mut answer = String::with_capacity(bytes.max(text.len()));
    answer.push_str(text);
    if room > END.len() {
        answer.push('\n');
        let full = bytes - END.len();
        for number in 1.. {
            let line = format!("line {number:07} of the filler, here to be counted\n");
            let left = full - answer.len();
            answer.push_str(&line[..left.min(line.len())]);
            if left <= line.len() {
                break;
            }
        }
    }
    answer.push_str(end);
    answer
}
