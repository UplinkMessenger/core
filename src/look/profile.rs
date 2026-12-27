//! The profiler collects frame timings in the host. Summarise them here at the end of a recording.
use crate::json::Json;
use crate::text::units;
use crate::{calls, wire};
wire! {
    pub struct ProfilePeak {
        pub cpu:Option<i64>,pub memory:Option<i64>,pub peak_cpu:Option<i64>,pub peak_memory:Option<i64>,
    }
    pub struct ProfileCpus {
        pub average:Option<i64>,pub during:Option<i64>,pub outside:Option<i64>,
    }
    pub struct ProfileCounts {pub count:i64,pub total:i64,pub longest:i64,pub empty:i64}
    pub struct ProfileBeat {pub lag:i64,pub stall:bool,pub sample:bool}
    pub struct ProfileInterval {
        pub now:i64,pub accounted:i64,pub active:bool,pub cpu:Option<i64>,pub before:Option<i64>,pub during:Option<i64>,
    }
    pub struct ProfileSummary {pub elapsed:i64,pub during:Option<i64>}
    pub struct ProfileWork {pub ms:i64,pub load:bool,pub observed:bool,pub switched:bool,pub trial:bool}
}
fn field(row: &Json, i: usize) -> i64 {
    row.list().and_then(|r| r.get(i)).and_then(Json::int).unwrap_or_default()
}
fn score(row: &Json) -> i64 {
    profile_sample_score(field(row, 4), field(row, 5), Some(field(row, 2)))
}
fn encode(fields: &Json) -> String {
    let mut out = String::from("{\n");
    for (i, (name, value)) in fields.members().iter().enumerate() {
        if i != 0 {
            out.push_str(",\n")
        }
        out.push_str(&Json::Text(name.to_owned()).to_string());
        out.push_str(": ");
        out.push_str(&value.to_string());
    }
    out.push_str("\n}");
    out
}
fn area(screen: &str) -> &str {
    match screen.split('/').next().unwrap_or_default() {
        s @ ("settings" | "conversation" | "circle" | "inbox" | "call" | "plugins" | "tldr" | "home" | "shop" | "profile" | "files") => s,
        _ => "other",
    }
}

calls! {
    now {
        /// Elapsed times are milliseconds, process times are microseconds.
        pub fn profile_cpu(after:Option<i64>,before:Option<i64>,ms:i64)->Option<i64>{
            let delta=after?.checked_sub(before?)?;
            (ms>0&&delta>=0).then(||(delta as f64/(10.0*ms as f64)).round() as i64)
        }
        pub fn profile_sample_score(lag:i64,slow:i64,cpu:Option<i64>)->i64 {
            lag.saturating_add(slow.saturating_mul(100)).saturating_add(cpu.unwrap_or_default())
        }
        pub fn profile_memory(bytes:Option<i64>)->Option<i64>{
            bytes.map(|value| (value as f64 / 1048576.0).round() as i64)
        }
        /// Very short final intervals contribute to the mean, never the CPU peak.
        pub fn profile_peak(after:Option<i64>,before:Option<i64>,ms:i64,bytes:Option<i64>,peak_cpu:Option<i64>,peak_memory:Option<i64>)->ProfilePeak{
            let cpu=profile_cpu(after,before,ms);
            let memory=profile_memory(bytes);
            let peak_cpu=cpu.filter(|_| ms>=100).map(|n|n.max(peak_cpu.unwrap_or_default())).or(peak_cpu);
            let peak_memory=memory.map(|n|n.max(peak_memory.unwrap_or_default())).or(peak_memory);
            ProfilePeak{cpu,memory,peak_cpu,peak_memory}
        }
        /// A partial or missing summary counter cannot be subtracted from the whole process.
        pub fn profile_cpus(after:Option<i64>,before:Option<i64>,ms:i64,busy:i64,during:Option<i64>)->ProfileCpus {
            let other=ms.saturating_sub(busy);
            let base=before.zip(during).map(|(a,b)|a.wrapping_add(b));
            ProfileCpus{
                average:profile_cpu(after,before,ms),
                during:if busy<100{None}else{profile_cpu(during,Some(0),busy)},
                outside:if other<100{None}else{profile_cpu(after,base,other)},
            }
        }
        pub fn profile_counts(prior:ProfileCounts,ms:i64,failed:bool)->ProfileCounts{
            ProfileCounts{count:prior.count.saturating_add(1),total:prior.total.saturating_add(ms),
                longest:prior.longest.max(ms),empty:prior.empty.saturating_add(i64::from(failed))}
        }
        /// Keep the area, never the path a person opened.
        pub fn profile_area(screen:&str)->String{area(screen).into()}
        /// A shorter final interval is still counted.
        pub fn profile_beat(now:i64,beat:i64,sample:i64,last:bool)->ProfileBeat{
            let lag=now.saturating_sub(beat).saturating_sub(100).max(0);
            let ms=now.saturating_sub(sample);
            ProfileBeat{lag,stall:lag>=50,sample:ms>0&&(last||ms>=1000)}
        }
        /// Split app CPU at summary boundaries. A missing counter invalidates a partial total.
        pub fn profile_summary(interval:ProfileInterval)->ProfileSummary {
            let i=interval;
            if !i.active{return ProfileSummary{elapsed:0,during:i.during}}
            let during=i.cpu.zip(i.before).filter(|(now,was)|now>=was).and_then(|(now,was)|i.during?.checked_add(now.checked_sub(was)?));
            ProfileSummary{elapsed:i.now.saturating_sub(i.accounted).max(0),during}
        }
        /// Failed loads do not change which engine is in use.
        pub fn profile_work(task:&str,start:i64,end:i64,empty:bool,model:Option<&str>,prior:Option<&str>)->ProfileWork{
            let load=task=="load"&&model.is_some();
            let observed=model.is_some()&&(task=="generate"||load&&!empty);
            ProfileWork{ms:end.saturating_sub(start).max(0),load,observed,switched:observed&&prior.is_some()&&prior!=model,trial:task=="trial"}
        }
        /// Nearest-rank percentiles and maximum, in milliseconds to one decimal place.
        pub fn profile_distribution(mut_times:Vec<i64>)->Vec<f64> {
            let mut times=mut_times;
            if times.is_empty(){return vec![]}
            times.sort_unstable();
            [50usize,95,99,100].into_iter().map(|p|(times[(p*times.len()).div_ceil(100)-1] as f64/100.0).round()/10.0).collect()
        }
        /// Assign slow frames to the first interval ending at or after their finish.
        pub fn profile_slow(frames:Vec<i64>,ends:Vec<i64>)->Vec<u32>{
            let mut sorted=frames;
            sorted.sort_unstable();
            let mut i=0;
            ends.into_iter().map(|end|{
                let before=i;
                while i<sorted.len()&&sorted[i]<=end{i+=1}
                (i-before) as u32
            }).collect()
        }
        /// Keep the most informative samples within a ticket's limit, then put them back in time order.
        pub fn profile_report(fields:&str,samples:&str,limit:u32)->Option<String>{
            let fields=Json::read(fields)?;
            fields.map()?;
            Some(bounded(fields,Json::read(samples)?.list()?.to_vec(),limit))
        }
    }
}

pub(super) fn bounded(mut fields: Json, mut rows: Vec<Json>, limit: u32) -> String {
    let key = "samples_endMs_area_cpuPct_rssMiB_lagMs_slowFrames_summaryMs";
    fields = fields.and("sampleCount", Some(rows.len() as i64)).and(key, Some(Json::List(vec![])));
    let mut room = (limit as usize).saturating_sub(units::length(&encode(&fields)));
    rows.sort_by_key(|row| std::cmp::Reverse(score(row)));
    let mut selected = vec![];
    for row in rows {
        let cost = units::length(&row.to_string()) + 1;
        if cost > room {
            break;
        }
        room -= cost;
        selected.push(row);
    }
    selected.sort_by_key(|r| field(r, 0));
    encode(&fields.and(key, Some(Json::List(selected))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recorded_cpu_intervals_and_memory_rounding() {
        let data = Json::read(include_str!("../../vectors/profile_sample_v3.json")).unwrap();
        for (i, row) in data.get("rows").unwrap().list().unwrap().iter().enumerate() {
            let [used, during, work, outside, inside] = row.list().unwrap() else { panic!() };
            let work = work.int().unwrap();
            let split = profile_cpus(used.int(), Some(1000), 200, work, during.int());
            assert_eq!(split.during, inside.int());
            assert_eq!(split.outside, outside.int());
            let peak = profile_peak(used.int(), Some(1000), work, None, Some(7), None);
            assert_eq!(peak.peak_cpu, data.get("peaks").unwrap().list().unwrap()[i].int());
        }
        for row in data.get("memory").unwrap().list().unwrap() {
            let [bytes, mib] = row.list().unwrap() else { panic!() };
            assert_eq!(profile_memory(bytes.int()), mib.int());
        }
        let prior = ProfileCounts { count: 2, total: 100, longest: 90, empty: 1 };
        assert_eq!(profile_counts(prior, 110, true), ProfileCounts { count: 3, total: 210, longest: 110, empty: 2 });
    }

    #[test]
    fn sample_boundaries() {
        assert_eq!(profile_slow(vec![201, 200, 100, 98], vec![100, 200]), [2, 1]);
        assert_eq!(profile_distribution(vec![3100, 1000, 2400]), [2.4, 3.1, 3.1, 3.1]);
        assert_eq!(profile_cpu(Some(4000), Some(3000), 100), Some(1));
        assert_eq!(profile_cpu(Some(2000), Some(3000), 100), None);
        assert_eq!(profile_area("custom/room"), "other");
        assert!(!profile_work("load", 0, 10, true, Some("a"), Some("b")).switched);
        let rows = r#"[[1,"home",0,0,0,0,0],[2,"home",1,0,0,1,0]]"#;
        let full = profile_report("{}", rows, 2000).unwrap();
        let short = profile_report("{}", rows, full.len() as u32 - 1).unwrap();
        assert!(short.contains("[2,"));
        assert!(!short.contains("[1,"));
    }
}
