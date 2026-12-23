//! The lighting effects, drawn by the app.
use super::*;

pub fn scale(c: [u8; 3], k: f64) -> [u8; 3] {
    c.map(|x| (x as f64 * k.clamp(0.0, 1.0)) as u8)
}
/// Fully saturated color at hue h (in turns; any real number).
pub fn hue(h: f64) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u8 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [r, g, b].map(|v: f64| (v * 255.0) as u8)
}
pub fn mix(a: [u8; 3], b: [u8; 3], k: f64) -> [u8; 3] {
    let k = k.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * k) as u8)
}
pub fn brighter(a: [u8; 3], b: [u8; 3]) -> [u8; 3] {
    [0, 1, 2].map(|i| a[i].max(b[i]))
}
/// splitmix64: deterministic noise, so Confetti needs no stored random state.
pub fn noise(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
pub const SUN: [[u8; 3]; 2] = [[255, 40, 0], [255, 190, 0]];
pub const TWILIGHT: [[u8; 3]; 2] = [[110, 0, 255], [0, 140, 255]];
pub const FLAME: [[u8; 3]; 3] = [[255, 220, 90], [255, 110, 0], [180, 0, 0]];
/// Effects that light keys as they're pressed. Only these read which keys are down.
pub fn reactive(effect: &str) -> bool {
    matches!(effect, "fade" | "explosion" | "flame")
}
/// Effects whose frames change over time. The others only need a keepalive resend.
pub fn animated(effect: &str) -> bool {
    !matches!(effect, "static" | "perkey")
}
/// Seconds per cycle of the keyboard effect: `slow` at 0% speed, `quick` at 100%.
/// For the key-press effects it is how long a lit key takes to fade.
pub fn cycle(c: &Config) -> f64 {
    let (slow, quick) = match c.kb_effect.as_str() {
        "breathing" => (8.0, 1.5),
        "spectrum" => (20.0, 3.0),
        "wave" => (6.0, 1.5),
        "sun" | "twilight" => (10.0, 2.0),
        "swipe" => (4.0, 0.8),
        "confetti" => (1.6, 0.4),
        _ => (2.0, 0.4),
    };
    slow - (slow - quick) * c.kb_speed as f64 / 100.0
}
/// One frame of keyboard lighting, indexed by LED value, t seconds into the effect.
/// `pressed` holds when each LED's key was last seen down (reactive effects only).
pub fn keyboard_colors(c: &Config, t: f64, pressed: &[f64; 94]) -> [[u8; 3]; 94] {
    use std::f64::consts::TAU;
    let base = rgb(&c.color).unwrap_or([139, 92, 246]);
    let p = cycle(c);
    let mut out = [base; 94];
    match c.kb_effect.as_str() {
        "perkey" => {
            for (k, v) in &c.keys {
                if let Some(x) = rgb(v) {
                    out[*k as usize] = x
                }
            }
        }
        "breathing" => out = [scale(base, 0.5 - 0.5 * (t * TAU / p).cos()); 94],
        "spectrum" => out = [hue(t / p); 94],
        "wave" => {
            for (v, x, _, _) in HYPERX_KEYS {
                out[v as usize] = hue(t / p - x as f64 / 73.0)
            }
        }
        "sun" | "twilight" => {
            let [a, b] = if c.kb_effect == "sun" { SUN } else { TWILIGHT };
            for (v, x, r, _) in HYPERX_KEYS {
                let at = t / p - x as f64 / 73.0 - r as f64 / 12.0;
                out[v as usize] = mix(a, b, 0.5 + 0.5 * (TAU * at).sin())
            }
        }
        "swipe" => {
            // A band of the main color crosses the keyboard, then the next pass starts.
            let p = (t / p).fract() * 93.0 - 10.0;
            for (v, x, _, _) in HYPERX_KEYS {
                out[v as usize] = scale(base, 1.0 - (x as f64 - p).abs() / 10.0)
            }
        }
        "confetti" => {
            // Each key gets its own timeslots; about one slot in five flashes a random color.
            let slot = p;
            for (v, _, _, _) in HYPERX_KEYS {
                let at = t / slot + (noise(v as u64) % 1000) as f64 / 1000.0;
                let h = noise(((v as u64) << 32) ^ at.floor() as u64);
                out[v as usize] = if h.is_multiple_of(5) {
                    scale(hue((h >> 8) as f64 / 4096.0), 1.0 - at.fract())
                } else {
                    [0; 3]
                }
            }
        }
        "fade" | "explosion" | "flame" => {
            let life = p;
            out = [[0; 3]; 94];
            for (v, x, r, _) in HYPERX_KEYS {
                let age = t - pressed[v as usize];
                if !(0.0..life).contains(&age) {
                    continue;
                }
                let f = age / life;
                match c.kb_effect.as_str() {
                    "fade" => out[v as usize] = brighter(out[v as usize], scale(base, 1.0 - f)),
                    "flame" => {
                        // Flares yellow, then burns down through orange to red.
                        let fire = if f < 0.3 {
                            mix(FLAME[0], FLAME[1], f / 0.3)
                        } else {
                            mix(FLAME[1], FLAME[2], (f - 0.3) / 0.7)
                        };
                        out[v as usize] = brighter(out[v as usize], scale(fire, 1.0 - f * f))
                    }
                    _ => {
                        // A ring of the main color spreads out from the key (rows are 4 units apart).
                        for (w, x2, r2, _) in HYPERX_KEYS {
                            let d = (x2 as f64 - x as f64).hypot((r2 as f64 - r as f64) * 4.0);
                            let k = (1.0 - (d - f * 40.0).abs() / 5.0) * (1.0 - f);
                            out[w as usize] = brighter(out[w as usize], scale(base, k))
                        }
                    }
                }
            }
        }
        _ => {}
    }
    let level = if c.rgb_enabled && !c.lights_off {
        c.brightness as f64 / 100.0
    } else {
        0.0
    };
    out.map(|x| scale(x, level))
}
/// What a synced zone (the keyboard's effect) or one with its own look plays, as if on the keyboard.
fn zone_look(c: &Config, z: &Zone) -> Config {
    if z.sync {
        return Config {
            keys: Default::default(),
            ..c.clone()
        };
    }
    Config {
        kb_effect: z.effect.clone(),
        color: z.color.clone(),
        brightness: z.brightness,
        kb_speed: z.speed,
        rgb_enabled: z.effect != "off",
        lights_off: c.lights_off,
        ..Default::default()
    }
}
/// The color a motherboard zone or the graphics card shows t seconds in, on the same clock as the
/// keyboard. A synced one shows the keyboard effect's closest match in a single color.
pub fn zone_color(c: &Config, z: &Zone, t: f64) -> [u8; 3] {
    let mut look = zone_look(c, z);
    look.kb_effect = zone_effect(&look.kb_effect).into();
    keyboard_colors(&look, t, &[f64::NEG_INFINITY; 94])[0]
}
/// The same for a graphics card that plays its light by itself. What doesn't show stays 0, so that
/// changing it sends nothing.
pub fn zone_play(c: &Config, z: &Zone) -> Look {
    let mut look = zone_look(c, z);
    let effect = match zone_effect(&look.kb_effect) {
        _ if look.lights_off || !look.rgb_enabled => Effect::Solid,
        "static" => Effect::Solid,
        "breathing" => Effect::Breathing,
        _ => Effect::Cycle,
    };
    look.kb_effect = "static".into();
    let color = keyboard_colors(&look, 0.0, &[f64::NEG_INFINITY; 94])[0];
    let (speed, brightness) = (look.kb_speed, look.brightness);
    let (color, brightness, speed) = match effect {
        Effect::Solid => (color, 0, 0),
        Effect::Breathing => (color, 0, speed),
        Effect::Cycle => ([0; 3], brightness, speed),
    };
    Look {
        effect,
        color,
        brightness,
        speed,
    }
}
pub fn zone_colors(c: &Config, t: f64) -> Vec<[u8; 3]> {
    c.zones.iter().map(|z| zone_color(c, z, t)).collect()
}
/// The colors of a device's LEDs t seconds in, given where each is from 0 (left) to 1 (right): the
/// keyboard's effect as its number row shows it.
pub fn led_colors(c: &Config, z: &Zone, t: f64, leds: &[f64]) -> Vec<[u8; 3]> {
    let mut look = zone_look(c, z);
    if reactive(&look.kb_effect) || look.kb_effect == "perkey" {
        look.kb_effect = "static".into();
    }
    let keys = keyboard_colors(&look, t, &[f64::NEG_INFINITY; 94]);
    let row = HYPERX_KEYS.iter().filter(|k| k.2 == 1);
    let row: Vec<_> = row.map(|k| keys[k.0 as usize]).collect();
    let color = |x: &f64| {
        let at = x.clamp(0.0, 1.0) * (row.len() - 1) as f64;
        let next = (at as usize + 1).min(row.len() - 1);
        mix(row[at as usize], row[next], at.fract())
    };
    leds.iter().map(color).collect()
}
/// Whether an LED strip with this look needs new colors 20 times a second.
pub fn leds_move(c: &Config, z: &Zone) -> bool {
    let effect = if z.sync { &c.kb_effect } else { &z.effect };
    !c.lights_off && animated(effect) && !reactive(effect) && effect != "off"
}
pub fn zone_effect(effect: &str) -> &str {
    match effect {
        "confetti" => "spectrum",
        "swipe" => "breathing",
        "breathing" | "spectrum" | "wave" | "sun" | "twilight" => effect,
        _ => "static",
    }
}
/// Whether a zone needs a new color 20 times a second.
pub fn zone_moves(c: &Config, z: &Zone) -> bool {
    !c.lights_off && animated(zone_effect(if z.sync { &c.kb_effect } else { &z.effect }))
}
