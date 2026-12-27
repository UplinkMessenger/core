//! A recording's words and the clock of the lossless side channel.
use crate::{calls,wire};
use std::fmt::Write;

wire! {
    pub struct SpokenLine {
        pub who: String,
        pub start: i64,
        pub end: i64,
        pub text: String,
    }
    pub struct MusicHeader {
        pub at: i64,
        pub frames: u32,
        pub flac: bool,
    }
}

fn clock(ms:i64) -> String {
    let (s,m)=(ms/1000,ms/60_000);
    if m>=60 {format!("{}:{:02}:{:02}",m/60,m%60,s%60)} else {format!("{m}:{:02}",s%60)}
}

fn subtitle(ms:i64) -> String {
    format!("{:02}:{:02}:{:02},{:03}",ms/3_600_000,ms/60_000%60,ms/1000%60,ms%1000)
}

// The smoothed buffer level retains fractional frames at both thresholds.
fn correction(direction: i32, offset: f64) -> i32 {
    if direction == 0 {
        if offset.abs() > 48_000.0 / 12.0 { offset.signum() as i32 } else { 0 }
    } else if offset * f64::from(direction) < 48_000.0 / 50.0 {
        0
    } else {
        direction
    }
}

#[cfg(test)]
mod tests {
    use super::correction;

    #[test]
    fn fractional_buffer_offsets_keep_both_thresholds() {
        for sign in [-1, 1] {
            let scale = f64::from(sign);
            assert_eq!(correction(0, scale * 4000.0), 0);
            assert_eq!(correction(0, scale * 4000.01), sign);
            assert_eq!(correction(sign, scale * 960.0), sign);
            assert_eq!(correction(sign, scale * 959.99), 0);
        }
    }
}

calls! {
    now {
        /// A stable sort preserves track order for simultaneous speech.
        pub fn spoken_order(tracks: Vec<Vec<SpokenLine>>) -> Vec<SpokenLine> {
            let mut lines:Vec<_>=tracks.into_iter().flatten().collect();
            lines.sort_by_key(|line|line.start);
            lines
        }
        pub fn spoken_time(ms: i64) -> String {clock(ms)}
        pub fn spoken_text(lines: Vec<SpokenLine>, summary: Option<&str>, subtitles: bool) -> String {
            let mut out=String::new();
            if !subtitles && let Some(summary)=summary { let _=writeln!(out,"{summary}"); }
            for (i,line) in lines.into_iter().enumerate() {
                if i!=0 || (!subtitles && summary.is_some()) {out.push('\n');}
                if subtitles {
                    let _=writeln!(out,"{}\n{} --> {}\n{}: {}",i+1,subtitle(line.start),subtitle(line.end),line.who,line.text);
                } else {
                    let _=write!(out,"[{}] {}: {}",clock(line.start),line.who,line.text);
                }
            }
            out
        }
        pub fn music_header(bytes: &[u8], most: u32) -> Option<MusicHeader> {
            let &[1,flags,a,b,c,d,e,f,g,h,i,j,..]=bytes else {return None};
            let frames=u32::from(u16::from_le_bytes([a,b]));
            let len=u16::from_le_bytes([i,j]) as usize;
            if flags>1 || !(16..=most).contains(&frames) || len==0 || bytes.len()!=12+len ||
                len>most as usize*4+64 || flags==0 && len!=frames as usize*4 {return None;}
            Some(MusicHeader{at:i64::from_le_bytes([c,d,e,f,g,h,0,0]),frames,flac:flags==1})
        }
        pub fn music_adjust(direction: i32, offset: f64) -> i32 {
            correction(direction,offset)
        }
    }
}
