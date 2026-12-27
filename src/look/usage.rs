//! Memory pressure and the performance log. Times are in microseconds.
use super::meter::{ASLEEP, AWAY, HERE, SPIKE, STALL, SUMMARY};
use crate::text::units;
use crate::{calls, wire};

wire! {
    pub struct MemoryRules {
        pub saving:i64,pub critical:i64,pub leave_saving:i64,pub leave_critical:i64,
        pub tighten:u32,pub urgent:u32,pub recover:u32,
        pub hold:i64,pub pressure:i64,pub fallback:i64,pub forced:bool,
    }
    pub struct MemoryReading {
        pub tier:u32,pub low:u32,pub very_low:u32,pub good:u32,
        pub tightened:Option<i64>,pub pressure:Option<i64>,pub changed:Option<i64>,pub delay:Option<i64>,
    }
    pub struct UsageReading {
        pub cpu:Option<f64>,pub sleep:bool,pub stall:bool,pub late:i64,pub summary:bool,
        pub since:Option<i64>,pub total:f64,pub count:i64,pub spike:bool,pub lasted:i64,pub mean:Option<f64>,
    }
    pub struct UsageInterval {
        pub at:i64,pub elapsed:i64,pub gap:bool,pub seen:bool,pub summary_at:Option<i64>,
        pub used:Option<i64>,pub previous:Option<i64>,pub since:Option<i64>,pub total:f64,pub count:i64,
    }
    pub struct UsageMinute {
        pub wall:i64,pub cpu:Option<i64>,pub before:Option<i64>,pub memory:Option<i64>,
        pub seen:bool,pub away:bool,pub threads:Option<Vec<ThreadReading>>,pub earlier:Option<Vec<ThreadReading>>,
    }
    pub struct UsageTotals {pub cpu:Option<f64>,pub memory:Option<i64>,pub visibility:String,pub busy:Vec<ThreadShare>}
    pub struct ThreadReading {pub name:String,pub micros:i64}
    pub struct ThreadShare {pub name:String,pub percent:f64}
}

impl MemoryReading {
    fn change(&mut self, now: i64, tier: u32) {
        if tier > self.tier {
            self.tightened = Some(now);
        }
        self.tier = tier;
        self.changed = Some(now);
        self.good = 0;
    }

    fn sample(&mut self, r: &MemoryRules, now: i64, bytes: i64) {
        self.very_low = if bytes <= r.critical { self.very_low.saturating_add(1) } else { 0 };
        self.low = if bytes <= r.saving { self.low.saturating_add(1) } else { 0 };
        if bytes <= r.saving {
            self.good = 0;
        }
        if self.tier != 2 && self.very_low >= r.urgent {
            return self.change(now, 2);
        }
        if self.tier == 0 && self.low >= r.tighten {
            return self.change(now, 1);
        }
        let required = if self.tier == 2 { r.leave_critical } else { r.leave_saving };
        if self.tier <= u32::from(r.forced) || bytes < required {
            self.good = 0;
            return;
        }
        self.good = self.good.saturating_add(1);
        let held = [self.tightened, self.changed].into_iter().flatten().any(|at| at.saturating_add(r.hold) > now)
            || self.pressure.is_some_and(|at| at.saturating_add(r.pressure) > now);
        if self.good >= r.recover && !held {
            self.change(now, self.tier - 1);
        }
    }

    fn delay(&self, r: &MemoryRules, now: i64) -> Option<i64> {
        if self.tier <= u32::from(r.forced) {
            return None;
        }
        let base = self.changed.or(self.pressure).or(self.tightened)?;
        Some(base.saturating_add(if self.tier == 2 { r.pressure } else { r.fallback }).saturating_sub(now).max(0))
    }
}

calls! {
    now {
        /// Pressure is immediate. Samples and the fallback timer can each restore one level at a time.
        pub fn memory_reading(rules:MemoryRules,prior:Option<MemoryReading>,now:i64,available:Option<i64>,pressure:bool,wake:bool)->MemoryReading {
            let mut next=prior.unwrap_or(MemoryReading{tier:u32::from(rules.forced),low:0,very_low:0,good:0,tightened:None,pressure:None,changed:None,delay:None});
            if pressure {
                next.pressure=Some(now);
                next.tightened=Some(now);
                next.low=0;
                next.very_low=0;
                next.change(now,2);
            } else if let Some(bytes)=available {next.sample(&rules,now,bytes);}
            else if wake && next.delay(&rules,now)==Some(0) {next.change(now,next.tier-1);}
            next.delay=next.delay(&rules,now);
            next
        }
        /// A sample after sleep starts a fresh minute. A run of high readings counts as one spike.
        pub fn usage_reading(sample:UsageInterval)->UsageReading {
            let s=sample;
            let late=s.elapsed.saturating_sub(if s.seen {HERE} else {AWAY});
            let sleep=!s.gap && s.seen && late>=ASLEEP;
            let stall=!s.gap && s.seen && !sleep && late>=STALL;
            let summary=!sleep && s.summary_at.is_some_and(|t|s.at.saturating_sub(t)>=SUMMARY);
            let cpu=s.used.zip(s.previous).filter(|_|!sleep && s.elapsed>0).map(|(used,before)|100.0*used.saturating_sub(before) as f64/s.elapsed as f64);
            let mut out=UsageReading{cpu,sleep,stall,late,summary,since:s.since,total:s.total,count:s.count,spike:false,lasted:0,mean:None};
            let start=s.at.saturating_sub(s.elapsed);
            if let Some(cpu)=cpu {
                if cpu>=SPIKE {
                    if s.since.is_none(){out.since=Some(start);out.spike=true;out.total=0.0;out.count=0;}
                    out.count=out.count.saturating_add(1);
                    out.total+=cpu;
                } else if let Some(at)=s.since {
                    out.mean=Some(s.total/s.count.max(1) as f64);
                    out.lasted=start.saturating_sub(at);
                    out.since=None;
                }
            }
            out
        }
        pub fn usage_minute(minute:UsageMinute)->UsageTotals {
            let cpu=minute.cpu.zip(minute.before).filter(|_|minute.wall>0)
                .map(|(after,before)|100.0*after.saturating_sub(before) as f64/minute.wall as f64);
            let visibility=match (minute.seen,minute.away) {
                (_,false)=>"seen", (true,true)=>"mixed", (false,true)=>"away",
            };
            let busy=if let Some((threads,earlier))=minute.threads.zip(minute.earlier) {
                let old=earlier.into_iter().map(|t|(t.name,t.micros)).collect::<std::collections::HashMap<_,_>>();
                let deltas=threads.into_iter().map(|mut t| {
                    t.micros=t.micros.saturating_sub(old.get(&t.name).copied().unwrap_or_default());
                    t
                }).collect();
                usage_threads(deltas,minute.wall)
            } else { vec![] };
            UsageTotals{cpu,visibility:visibility.into(),memory:super::profile::profile_memory(minute.memory),busy}
        }
        /// Linux task names may contain spaces and closing parentheses.
        pub fn usage_thread(line:&str)->Option<ThreadReading> {
            let (_,rest)=line.split_once('(')?;
            let (name,tail)=rest.rsplit_once(')')?;
            let mut fields=tail.split_whitespace().skip(11);
            let own:i64=fields.next()?.parse().ok()?;
            let system:i64=fields.next()?.parse().ok()?;
            Some(ThreadReading{name:name.into(),micros:own.checked_add(system)?.checked_mul(10_000)?})
        }
        /// The busiest six threads over a minute.
        pub fn usage_threads(threads:Vec<ThreadReading>,wall:i64)->Vec<ThreadShare> {
            if wall<=0 {return vec![];}
            let mut shares:Vec<_>=threads.into_iter().map(|t|ThreadShare{name:t.name,percent:100.0*t.micros as f64/wall as f64}).filter(|t|t.percent>=0.05).collect();
            shares.sort_by(|a,b|b.percent.total_cmp(&a.percent));
            shares.truncate(6);
            shares
        }
        /// Plain words for the developer log, without control or direction-changing marks.
        pub fn log_words(text:&str,limit:u32)->Option<String> {
            if units::length(text)>limit as usize {return None;}
            Some(text.chars().filter_map(|c|match c {
                '\u{61c}'|'\u{200e}'|'\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'=>None,
                c if c.is_control()=>Some(' '),
                _=>Some(c),
            }).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summary_average_visibility_and_thread_deltas() {
        let data = crate::json::Json::read(include_str!("../../vectors/usage_minute_v3.json")).unwrap();
        let labels = crate::json::Json::read(include_str!("../../vectors/profile_sample_v3.json")).unwrap();
        for (i, row) in data.get("rows").unwrap().list().unwrap().iter().enumerate() {
            let [used, before, wall, expected] = row.list().unwrap() else { panic!() };
            let minute = UsageMinute {
                wall: wall.int().unwrap(),
                cpu: used.int(),
                before: before.int(),
                memory: Some(1048576),
                seen: i & 1 != 0,
                away: i & 2 != 0,
                threads: Some(vec![ThreadReading { name: "ui".into(), micros: 75 }]),
                earlier: Some(vec![ThreadReading { name: "ui".into(), micros: 50 }]),
            };
            let totals = usage_minute(minute);
            assert_eq!(Some(totals.visibility.as_str()), labels.get("minute").unwrap().list().unwrap()[i % 4].str());
            assert_eq!(totals.memory, Some(1));
            assert_eq!(totals.cpu, expected.real());
            if wall.int().unwrap() > 0 {
                assert_eq!(totals.busy[0].percent, 1.0);
            } else {
                assert!(totals.busy.is_empty());
            }
        }
    }

    #[test]
    fn pressure_and_forced_saving() {
        let rules = MemoryRules {
            saving: 100,
            critical: 50,
            leave_saving: 150,
            leave_critical: 75,
            tighten: 2,
            urgent: 1,
            recover: 3,
            hold: 45,
            pressure: 120,
            fallback: 180,
            forced: true,
        };
        let low = memory_reading(rules.clone(), None, 0, None, true, false);
        assert_eq!((low.tier, low.delay), (2, Some(120)));
        let held = memory_reading(rules.clone(), Some(low), 119, None, false, true);
        assert_eq!(held.tier, 2);
        let now = memory_reading(rules, Some(held), 120, None, false, true);
        assert_eq!((now.tier, now.delay), (1, None));
    }
    #[test]
    fn sleep_is_not_a_stall() {
        let mut sample = UsageInterval {
            at: 70_000_000,
            elapsed: 32_000_000,
            seen: true,
            gap: false,
            summary_at: Some(0),
            used: Some(1_000_000),
            previous: Some(0),
            since: None,
            total: 0.0,
            count: 0,
        };
        let gap = usage_reading(sample.clone());
        assert!(gap.sleep && !gap.stall && !gap.summary && gap.cpu.is_none());
        sample.elapsed = 2_000_000;
        let busy = usage_reading(sample.clone());
        assert!(busy.spike && busy.summary);
        sample.since = busy.since;
        sample.total = busy.total;
        sample.count = busy.count;
        sample.at += 2_000_000;
        sample.used = Some(0);
        let done = usage_reading(sample);
        assert_eq!((done.mean, done.lasted), (Some(50.0), 2_000_000));
    }
}
