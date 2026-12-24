//! Minecraft 26.4.1 overworld clock: integer total ticks and source float partial/rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub total: i64,
    pub partial: f32,
    pub rate: f32,
    pub paused: bool,
    pub game_time: i64,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            total: 0,
            partial: 0.,
            rate: 1.,
            paused: false,
            game_time: 0,
        }
    }
}
impl Clock {
    pub fn tick(&mut self) {
        self.game_time = self.game_time.wrapping_add(1);
        if !self.paused {
            self.partial += self.rate;
            let n = self.partial.floor() as i32;
            self.partial -= n as f32;
            self.total = self.total.wrapping_add(n as i64);
        }
    }
    pub fn encode(self) -> String {
        format!(
            "world_clock {} {} {} {} {}\n",
            self.total,
            self.partial.to_bits(),
            self.rate.to_bits(),
            self.paused,
            self.game_time
        )
    }
    pub fn decode(row: &str) -> Option<Self> {
        let v = row.split_whitespace().collect::<Vec<_>>();
        if v.len() != 6 || v[0] != "world_clock" {
            return None;
        }
        let c = Self {
            total: v[1].parse().ok()?,
            partial: f32::from_bits(v[2].parse().ok()?),
            rate: f32::from_bits(v[3].parse().ok()?),
            paused: v[4].parse().ok()?,
            game_time: v[5].parse().ok()?,
        };
        if !c.partial.is_finite()
            || !(0. ..1.).contains(&c.partial)
            || !c.rate.is_finite()
            || c.rate < 0.
        {
            return None;
        }
        Some(c)
    }
}
pub fn verify(path: &std::path::Path) -> Result<String, String> {
    let mut clock = Clock::default();
    let (mut cases, mut ticks) = (0, 0);
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "C" => {
                clock = Clock {
                    total: v[2].parse().unwrap(),
                    partial: v[3].parse().unwrap(),
                    rate: v[4].parse().unwrap(),
                    paused: v[5] == "true",
                    game_time: 0,
                };
                cases += 1;
            }
            "T" => {
                clock.tick();
                if clock.total != v[3].parse::<i64>().unwrap()
                    || clock.partial.to_bits() != v[4].parse::<f32>().unwrap().to_bits()
                    || clock.rate.to_bits() != v[5].parse::<f32>().unwrap().to_bits()
                    || clock.paused != (v[6] == "true")
                {
                    return Err(format!("Source clock mismatch {l} actual {clock:?}"));
                }
                ticks += 1;
            }
            _ => return Err("Unknown clock row".into()),
        }
    }
    if (cases, ticks) != (72, 2520) {
        return Err("Incomplete clock reference".into());
    }
    Ok(format!(
        "source_clock_cases={cases}\nsource_clock_ticks={ticks}\nsource_clock_bit_mismatches=0\n"
    ))
}
#[test]
fn source_clock_when_supplied() {
    if let Ok(dir) = std::env::var("XYO_CLOCK_REFERENCE") {
        println!(
            "{}",
            verify(&std::path::PathBuf::from(dir).join("source-clock.tsv")).unwrap()
        );
    }
}
