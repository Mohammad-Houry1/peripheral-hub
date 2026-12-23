//! What the light chips on graphics cards are sent, and how each says that it's there. Never send what
//! saves to a card: 0xAA or 0x13 to a Gigabyte one, register 0x3F of MSI, 0x0E of the older ASUS chip,
//! 0xAA to the newer one's 0x80A0, 0x12 to ASRock, 0x1F, 0x23 or 0x90 of EVGA, 0x40 of Galax. Some
//! chips save by themselves: see `saves`.
use super::bus::Bus;
use crate::hardware::{Card, CardChip};
use std::{thread::sleep, time::Duration};

/// Something to send: a register, if the chip has them, and the bytes.
pub type Write = (Option<u8>, Vec<u8>);

/// What a card can play by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Solid,
    Breathing,
    Cycle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub effect: Effect,
    /// Already dimmed.
    pub color: [u8; 3],
    /// For the effect without a color of its own.
    pub brightness: u8,
    pub speed: u8,
}

impl CardChip {
    /// Whether it keeps, or may keep, every change in its own memory. That wears out, so these only
    /// get a look when it changes and play it themselves, instead of a stream of colors.
    pub fn saves(self) -> bool {
        use CardChip::*;
        matches!(
            self,
            Manli
                | RedDevil1
                | RedDevil2
                | Sapphire1
                | Sapphire3
                | ZotacTuring
                | Zotac2
                | ZotacBlackwell
        )
    }
    /// The effects to choose from, or none if it can show them all.
    pub fn effects(self) -> &'static [&'static str] {
        match self {
            CardChip::Sapphire1 | CardChip::Sapphire3 => &["off", "static", "spectrum"],
            _ if self.saves() => &["off", "static", "breathing", "spectrum"],
            _ => &[],
        }
    }
    /// How long it needs after a write.
    pub fn rest(self, register: Option<u8>) -> Duration {
        Duration::from_millis(match self {
            CardChip::Msi2 => 20,
            CardChip::RedDevil1 => 32,
            CardChip::RedDevil2 => 50,
            CardChip::ZotacBlackwell if register == Some(0x17) => 10,
            CardChip::ZotacBlackwell => 3,
            _ => 0,
        })
    }
}

fn set(register: u8, value: u8) -> Write {
    (Some(register), vec![value])
}
fn sets(list: &[(u8, u8)]) -> Vec<Write> {
    list.iter().map(|w| set(w.0, w.1)).collect()
}
/// Bytes without a register, filled up with zeros.
fn block(bytes: &[u8], len: usize) -> Write {
    let mut p = bytes.to_vec();
    p.resize(len, 0);
    (None, p)
}
/// ASUS's newer chip has 16-bit registers: one write says which, the next what goes there.
pub fn ene(register: u16, bytes: &[u8]) -> [Write; 2] {
    let value = match bytes {
        [one] => set(1, *one),
        _ => (Some(3), [&[bytes.len() as u8], bytes].concat()),
    };
    [(Some(0), register.to_be_bytes().to_vec()), value]
}
/// Colorful's commands end in the sum of their bytes.
fn colorful(mut p: Vec<u8>) -> Write {
    let sum: u16 = p.iter().map(|&b| b as u16).sum();
    p.extend(sum.to_le_bytes());
    (None, p)
}

/// What shows a steady color at full brightness; the app dims and animates colors itself. `first`
/// when the card may be in another mode, `lamps` as `answers` found them.
pub fn paint(chip: CardChip, lamps: &[u16], first: bool, color: [u8; 3]) -> Vec<Write> {
    let [r, g, b] = color;
    // Writes that are only needed once, then those of every color.
    let after = |once: &[(u8, u8)], list: &[(u8, u8)]| {
        let mut all = sets(if first { once } else { &[] });
        all.extend(sets(list));
        all
    };
    match chip {
        CardChip::Fusion2 | CardChip::Fusion2Long => {
            let end = if chip == CardChip::Fusion2 { 0 } else { 4 };
            let mode = first.then_some([0x88, 1, 0, 0x63]);
            mode.into_iter()
                .chain([[0x40, r, g, b]])
                .flat_map(|command| command.into_iter().chain(vec![0; end]))
                .map(|byte| (None, vec![byte]))
                .collect()
        }
        CardChip::Fusion2Zones => {
            let mut list = vec![];
            if first {
                list.extend((1..=4).map(|zone| block(&[0x88, 1, 0, 0x63, 0, zone], 8)));
            }
            list.push(block(&[0xB0, 1, r, g, b, r, g, b], 8));
            list.push(block(&[0xB1, 1, r, g, b], 8));
            list.push(block(&[0x40, r, g, b, 4], 8));
            list
        }
        CardChip::Blackwell => lamps
            .iter()
            .map(|&zone| block(&[0x12, 1, 1, 3, 10, r, g, b, 0, zone as u8], 64))
            .collect(),
        CardChip::Msi => after(
            &[(0x36, 100), (0x22, 0x13)],
            &[(0x26, 0), (0x30, r), (0x31, g), (0x32, b)],
        ),
        // These only take a color between idle mode and the mode it's for.
        CardChip::Msi2 => sets(&[
            (0x2E, 0),
            (0x22, 0x1C),
            (0x30, r),
            (0x31, g),
            (0x32, b),
            (0x36, 100),
            (0x22, 0x13),
        ]),
        CardChip::Aura => after(&[(7, 1)], &[(4, r), (5, g), (6, b)]),
        CardChip::Ene => {
            let mut list = vec![];
            if first {
                // Colors from the app, then apply.
                list.extend(ene(0x8020, &[1]));
                list.extend(ene(0x80A0, &[1]));
            }
            list.extend(lamps.iter().flat_map(|&lamp| ene(lamp, &[r, b, g])));
            list
        }
        // One command for all its lights, sent to the first.
        CardChip::Asrock => {
            let zone = lamps.first().map_or(0, |&l| l as u8);
            vec![block(
                &[0x10, 0, zone, 0x11, r, g, b, 0x80, 255, 0, 0x1A],
                12,
            )]
        }
        CardChip::Colorful => vec![colorful(vec![0xAA, 0xEF, 0x12, 3, 1, 255, r, g, b])],
        CardChip::Colorful2 => {
            let mut p = vec![0xAA, 0xEF, 1, 4, 0x88, 0x26];
            p.extend(color.repeat(38));
            vec![colorful(p)]
        }
        CardChip::ColorfulTuring => {
            let mut p = vec![8, 0, 0x20, 0x10, r, g, b];
            let sum = p.iter().fold(1u8, |sum, &b| sum.wrapping_add(b));
            p.push(sum.wrapping_neg());
            vec![(None, p)]
        }
        CardChip::Evga1 => after(&[(0x0C, 1)], &[(9, r), (0x0A, g), (0x0B, b)]),
        // ponytail: only the name on the side, some 1080 Ti also have a backplate at 2A or 4F
        CardChip::EvgaGp102 => after(
            &[(0x0C, 1)],
            &[
                (0x0E, 0xE5),
                (0x0E, 0xE9),
                (9, r),
                (0x0A, g),
                (0x0B, b),
                (0x0E, 0xE0),
            ],
        ),
        CardChip::Evga2 => {
            // Unlock, set, lock.
            let mut list = sets(&[(0x0E, 0xE5), (0x0E, 0xE9), (0x0E, 0xF5), (0x0E, 0xF9)]);
            list.extend(after(
                &[(0x60, 1)],
                &[(0x6C, r), (0x6D, g), (0x6E, b), (0x6F, 100)],
            ));
            list.extend(sets(&[(8, 1), (0x0E, 0xF0), (0x0E, 0xE0)]));
            list
        }
        CardChip::Evga3 => {
            let mut list = vec![];
            if first {
                list.push((Some(0xB2), vec![4, 0xC6, 0xEB, 0xEA, 0x15]));
            }
            list.extend(
                lamps
                    .iter()
                    .map(|&zone| (Some(0xC1 + zone as u8), vec![4, 255, r, g, b])),
            );
            if first {
                let mode = vec![9, 1, 1, 1, 1, 255, 255, 255, 255, 1];
                list.push((Some(0xC0), mode));
            }
            list
        }
        CardChip::Galax1 => after(&[(5, 0), (6, 1)], &[(2, r), (3, g), (4, b)]),
        CardChip::Galax2 => after(
            &[(0x27, 0), (0x30, 1), (0x2D, 3)],
            &[(2, r), (3, g), (4, b)],
        ),
        CardChip::Palit1 => sets(&[(3, r), (4, g), (5, b), (6, 255)]),
        CardChip::Palit2 => after(
            &[(0xE0, 0), (0x60, 1), (0x6F, 255)],
            &[(0x6C, r), (0x6D, g), (0x6E, b)],
        ),
        CardChip::Pny | CardChip::PnyEpicX => {
            let mode = if chip == CardChip::Pny { 6 } else { 9 };
            let led = |&lamp: &u16| {
                let [zone, led] = lamp.to_be_bytes();
                (Some(zone), vec![mode, 255, led, 0, r, g, b])
            };
            lamps.iter().map(led).collect()
        }
        _ => vec![],
    }
}

/// What makes a chip that saves play a look by itself.
pub fn play(chip: CardChip, lamps: &[u16], look: Look) -> Vec<Write> {
    let [r, g, b] = look.color;
    let Look { effect, speed, .. } = look;
    let mode = |solid, breathing, cycle| match effect {
        Effect::Solid => solid,
        Effect::Breathing => breathing,
        Effect::Cycle => cycle,
    };
    // Colors come dimmed.
    let brightness = mode(100, 100, look.brightness);
    // 0 to 100, as a number of steps down from the slowest.
    let steps = |of: u16| (speed as u16 * of / 100) as u8;
    match chip {
        CardChip::Zotac2 => {
            let zone = lamps.first().map_or(0, |&l| l as u8);
            let m = mode(0, 1, 2);
            // One look for when the card is idle and one for when it's busy.
            let set = |busy| {
                let look = [r, g, b, speed, brightness, 0, 0, 1];
                block(
                    &[&[0xA0, 1, 0, 0, 0, busy, zone, m], &look[..]].concat(),
                    21,
                )
            };
            vec![block(&[0xA0, 1], 21), set(0), set(1)]
        }
        CardChip::ZotacTuring => {
            vec![(None, vec![0xA0, 0, mode(0, 3, 4), r, g, b, 0, 9 - steps(9)])]
        }
        CardChip::ZotacBlackwell => lamps
            .iter()
            .flat_map(|&zone| {
                let mut look = vec![0, zone as u8, mode(1, 2, 3), r, g, b, 0, 0, 0];
                look.extend([brightness, speed]);
                look.resize(16, 0);
                let look = (0x20..).zip(look).map(|(at, value)| set(at, value));
                look.chain([set(0x17, 1)])
            })
            .collect(),
        CardChip::Manli => {
            let mut p = vec![1, 0, 0, 0, 0, 0, mode(0, 1, 1), r, g, b, speed, brightness];
            p.resize(30, 0);
            if effect == Effect::Cycle {
                p[7..10].fill(0);
                p[13] = 7;
            }
            vec![(Some(0xA0), p)]
        }
        CardChip::Sapphire1 if effect == Effect::Cycle => sets(&[(0, 1), (1, 0)]),
        CardChip::Sapphire1 => sets(&[(0, 4), (1, 0), (3, r), (4, g), (5, b)]),
        CardChip::Sapphire3 if effect == Effect::Cycle => {
            sets(&[(0x0F, 0), (0x13, 30 - steps(29)), (0x10, 2)])
        }
        CardChip::Sapphire3 => sets(&[(0x0F, 0), (0x1A, r), (0x1B, g), (0x1C, b), (0x10, 6)]),
        CardChip::RedDevil1 | CardChip::RedDevil2 => {
            let (sync, slowest, colors): (_, _, &[u8]) = if chip == CardChip::RedDevil1 {
                (0x12, 100, &[0x0E])
            } else {
                (4, 255, &[0x30, 0x31])
            };
            let level = (brightness as u16 * 255 / 100) as u8;
            let speed = slowest - steps(slowest as u16);
            let mut list = vec![
                (Some(sync), vec![0; 3]),
                (Some(1), vec![mode(1, 2, 6), level, speed]),
            ];
            if effect != Effect::Cycle {
                list.extend(colors.iter().map(|&at| (Some(at), vec![r, g, b])));
            }
            list
        }
        _ => vec![],
    }
}

/// Where the LEDs of ASUS's newer chip are, by its firmware's name and settings.
pub fn ene_lamps(name: &str, config: &[u8]) -> Vec<u16> {
    let (start, most, count) = match name {
        "LED-0116" | "DIMM_LED-0102" | "DIMM_LED-0103" | "AUMA0-E8K4-0101" => {
            (0x8000, 5, config[2])
        }
        "AUDA0-E6K5-0101" | "AUMA0-E6K5-0104" | "AUMA0-E6K5-0105" | "AUMA0-E6K5-0106" => {
            (0x8100, 32, config[2])
        }
        "AUMA0-E6K5-0008" | "AUMA0-E6K5-0107" | "AUMA0-E6K5-1107" | "AUMA0-E6K5-1110"
        | "AUMA0-E6K5-1111" | "AUMA0-E6K5-1113" | "AUMA0-E6K5-1114" => (0x8100, 32, config[3]),
        _ => return vec![],
    };
    (0..count.min(most) as u16)
        .map(|led| start + 3 * led)
        .collect()
}
/// The number that means all zones together on a Zotac card, by its firmware's name.
fn zotac_zone(name: &str) -> Option<u16> {
    Some(match name {
        "N653A-1013" | "N696E-1040" => 1,
        "N612A-1012" | "N612E-1011" | "N653E-1013" | "N675E-1019" | "N675E-1062" => 2,
        "N617E-1011" => 3,
        "N618A-1015" | "N618E-1013" => 5,
        "N675A-1019" | "N675A-1062" => 6,
        _ => return None,
    })
}
pub fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into()
}

/// The card's lamps, for the chips that need them, if the right chip answers. Changes no color.
pub fn answers(bus: &Bus, card: &Card) -> Option<Vec<u16>> {
    let at = card.address;
    let read = |register: Option<u8>, len: usize| {
        let mut data = vec![0; len];
        bus.read(at, register, &mut data).map(|_| data)
    };
    let get = |register: u8| read(Some(register), 1).map(|d| d[0]);
    let ask = |question: &[u8], len: usize, answer: usize| {
        bus.write(at, None, &block(question, len).1)?;
        read(None, answer)
    };
    let ene_get = |register: u16| {
        bus.write(at, Some(0), &register.to_be_bytes())?;
        get(0x81)
    };
    let ene_read = |start: u16, len: u16| {
        (start..start + len)
            .map(ene_get)
            .collect::<Option<Vec<_>>>()
    };
    let zones = || (0..card.zones as u16).collect::<Vec<_>>();
    let mut lamps = vec![];
    let right = match card.chip {
        CardChip::Fusion2 | CardChip::Fusion2Long => {
            let len = if card.chip == CardChip::Fusion2 { 4 } else { 8 };
            for b in block(&[0xAB], len).1 {
                bus.write(at, None, &[b])?;
            }
            let mut id = [0; 4];
            for b in id.chunks_mut(1) {
                bus.read(at, None, b)?;
            }
            // Those at 48 answer something else.
            at == 0x48 || id[0] == 0xAB && matches!(id[1], 0x10 | 0x11 | 0x12 | 0x14)
        }
        // A bus without the chip can echo the question.
        CardChip::Fusion2Zones => {
            let id = ask(&[0xAB], 8, 4)?;
            id[0] == 0xAB && id != [0xAB; 4]
        }
        CardChip::Blackwell => {
            lamps = zones();
            matches!(ask(&[0x10, 1], 64, 4)?[..], [1, 1 | 2, 1, _])
        }
        CardChip::Msi | CardChip::Msi2 => get(0x22).is_some(),
        CardChip::Aura => (get(0x20)?, get(0x21)?) == (0x15, 0x89),
        CardChip::Ene => {
            for i in 0..16 {
                if get(0xA0 + i)? != i {
                    return None;
                }
            }
            lamps = ene_lamps(&text(&ene_read(0x1000, 16)?), &ene_read(0x1C00, 4)?);
            !lamps.is_empty()
        }
        CardChip::Asrock => {
            bus.write(at, None, &block(&[0x14, 0, 1], 12).1)?;
            sleep(Duration::from_millis(20));
            let id = read(None, 32)?;
            let on = u16::from_le_bytes([id[4], id[5]]);
            lamps = (0..16).filter(|i| on >> i & 1 == 1).collect();
            // All of them would mean that nothing answered.
            on != 0 && on != 0xFFFF
        }
        CardChip::Colorful | CardChip::Colorful2 => {
            ask(&[0xAA, 0xEF, 0x81, 2, 0x1C, 2], 6, 64)?.starts_with(&[0xAA, 0xEF, 0x81])
        }
        CardChip::ColorfulTuring => read(None, 0x1B).is_some(),
        CardChip::Evga1 => matches!(get(0x0C)?, 0 | 1 | 2 | 5),
        CardChip::EvgaGp102 => (0..3).any(|_| matches!(get(4), Some(0x1F | 0x91))),
        // The first answer can be wrong.
        CardChip::Evga2 => (0..2).any(|_| matches!(get(0x60), Some(0 | 1 | 0x0F | 0x22))),
        CardChip::Evga3 => {
            let version = read(Some(0xB1), 6)?;
            let modes = read(Some(0xC0), 10)?;
            lamps = (0..4).filter(|&z| modes[5 + z as usize] > 0).collect();
            version != [0; 6] && version != [255; 6] && !lamps.is_empty()
        }
        CardChip::Galax1 => matches!(get(0)?, 0x27 | 0x30),
        CardChip::Galax2 => matches!((get(0)?, get(1)?), (0x80, _) | (1, 8)),
        CardChip::Manli => text(&ask(&[0xA0, 0xF1], 8, 32)?) == "N675M-1018",
        // Gainward's don't all say this, but have IDs of their own.
        CardChip::Palit1 => {
            let name = (7..12).map(get).collect::<Option<Vec<_>>>()?;
            name == b"PALIT" || card.brand == "Gainward"
        }
        CardChip::Palit2 => get(0)? == 0 && get(0xE0)? < 5,
        // Nothing is known to ask these: a write that isn't accepted shows that the chip is missing.
        CardChip::Pny => {
            lamps = vec![0x200, 0x201, 0x202];
            true
        }
        CardChip::PnyEpicX => {
            lamps = (0x400..0x418)
                .chain(0x200..0x200 + card.zones as u16)
                .collect();
            if card.zones == 19 {
                lamps.push(0xF00);
            }
            true
        }
        CardChip::RedDevil1 => read(Some(0x90), 3)? == [1, 5, 0],
        CardChip::RedDevil2 => matches!(read(Some(0x82), 3)?[..], [1, 5 | 0x32, 0]),
        CardChip::Sapphire1 | CardChip::Sapphire3 => read(None, 1).is_some(),
        CardChip::ZotacTuring => bus.write(at, None, &block(&[0xA0, 0xF1, 1], 8).1).is_some(),
        CardChip::Zotac2 => {
            lamps = vec![zotac_zone(&text(&ask(&[0xA0, 0xF1], 8, 32)?))?];
            true
        }
        CardChip::ZotacBlackwell => {
            lamps = zones();
            get(0x10).is_some()
        }
    };
    right.then_some(lamps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use CardChip::*;
    const COLOR: [u8; 3] = [1, 2, 3];
    const ALL: [CardChip; 27] = [
        Fusion2,
        Fusion2Long,
        Fusion2Zones,
        Blackwell,
        Msi,
        Msi2,
        Aura,
        Ene,
        Asrock,
        Colorful,
        Colorful2,
        ColorfulTuring,
        Evga1,
        EvgaGp102,
        Evga2,
        Evga3,
        Galax1,
        Galax2,
        Manli,
        Palit1,
        Palit2,
        Pny,
        PnyEpicX,
        RedDevil1,
        RedDevil2,
        Sapphire1,
        Sapphire3,
    ];
    const ZOTAC: [CardChip; 3] = [ZotacTuring, Zotac2, ZotacBlackwell];
    fn look(effect: Effect) -> Look {
        Look {
            effect,
            color: COLOR,
            brightness: 80,
            speed: 50,
        }
    }
    fn raw(bytes: &[u8]) -> Write {
        (None, bytes.to_vec())
    }
    fn set(register: u8, bytes: &[u8]) -> Write {
        (Some(register), bytes.to_vec())
    }
    /// Everything a chip can be sent.
    fn everything(chip: CardChip) -> Vec<Write> {
        let lamps = [0x8100, 0x8103, 2];
        if chip.saves() {
            let all = [Effect::Solid, Effect::Breathing, Effect::Cycle];
            all.iter()
                .flat_map(|&e| play(chip, &lamps, look(e)))
                .collect()
        } else {
            [true, false]
                .iter()
                .flat_map(|&first| paint(chip, &lamps, first, [9; 3]))
                .collect()
        }
    }
    #[test]
    fn gigabyte_msi_and_older_asus_colors() {
        let bytes = |chip, lamps: &[u16], first| paint(chip, lamps, first, COLOR);
        // The card this was tested on takes its commands byte by byte.
        let own: Vec<u8> = bytes(Fusion2, &[], true)
            .into_iter()
            .flat_map(|w| w.1)
            .collect();
        assert_eq!(own, [0x88, 1, 0, 0x63, 0x40, 1, 2, 3]);
        let long: Vec<u8> = bytes(Fusion2Long, &[], false)
            .into_iter()
            .flat_map(|w| w.1)
            .collect();
        assert_eq!(long, [0x40, 1, 2, 3, 0, 0, 0, 0]);
        let zones = bytes(Fusion2Zones, &[], false);
        assert_eq!(zones[0], raw(&[0xB0, 1, 1, 2, 3, 1, 2, 3]));
        assert_eq!(zones[2], raw(&[0x40, 1, 2, 3, 4, 0, 0, 0]));
        assert_eq!(bytes(Fusion2Zones, &[], true).len(), 7);
        let new = bytes(Blackwell, &[0, 1, 2, 3, 4, 5], false);
        assert_eq!((new.len(), new[5].1.len()), (6, 64));
        assert_eq!(new[5].1[..10], [0x12, 1, 1, 3, 10, 1, 2, 3, 0, 5]);
        let msi = bytes(Msi, &[], true);
        assert_eq!(msi[1], set(0x22, &[0x13]));
        assert_eq!(
            msi[3..],
            [set(0x30, &[1]), set(0x31, &[2]), set(0x32, &[3])]
        );
        assert_eq!(bytes(Aura, &[], true)[0], set(7, &[1]));
    }
    #[test]
    fn newer_asus_colors() {
        // Registers are 16 bits, the high byte first, and colors go red, blue, green.
        assert_eq!(
            paint(Ene, &[0x8100, 0x8103], true, COLOR),
            [
                set(0, &[0x80, 0x20]),
                set(1, &[1]),
                set(0, &[0x80, 0xA0]),
                set(1, &[1]),
                set(0, &[0x81, 0x00]),
                set(3, &[3, 1, 3, 2]),
                set(0, &[0x81, 0x03]),
                set(3, &[3, 1, 3, 2]),
            ]
        );
        assert_eq!(paint(Ene, &[0x8100], false, COLOR).len(), 2);
        // The older name has its LED count at another place and fewer LEDs.
        let mut config = [0; 4];
        config[2] = 9;
        config[3] = 2;
        assert_eq!(ene_lamps("AUMA0-E6K5-0107", &config), [0x8100, 0x8103]);
        assert_eq!(ene_lamps("AUMA0-E6K5-0104", &config).len(), 9);
        assert_eq!(ene_lamps("LED-0116", &config).len(), 5);
        assert!(ene_lamps("Something else", &config).is_empty());
        config[3] = 200;
        assert_eq!(ene_lamps("AUMA0-E6K5-0107", &config).len(), 32);
    }
    #[test]
    fn evga_colors() {
        assert_eq!(
            paint(Evga1, &[], true, COLOR),
            [
                set(0x0C, &[1]),
                set(9, &[1]),
                set(0x0A, &[2]),
                set(0x0B, &[3])
            ]
        );
        let old = paint(EvgaGp102, &[], false, COLOR);
        assert_eq!(old[..2], [set(0x0E, &[0xE5]), set(0x0E, &[0xE9])]);
        assert_eq!(old[5], set(0x0E, &[0xE0]));
        let turing = paint(Evga2, &[], true, COLOR);
        assert_eq!(turing[3], set(0x0E, &[0xF9]));
        assert_eq!(turing[4], set(0x60, &[1]));
        assert_eq!(turing[5], set(0x6C, &[1]));
        assert_eq!(turing[8], set(0x6F, &[100]));
        assert_eq!(
            turing[9..],
            [set(8, &[1]), set(0x0E, &[0xF0]), set(0x0E, &[0xE0])]
        );
        // Only the zones the card has: here the second and the fourth.
        let new = paint(Evga3, &[1, 3], true, COLOR);
        assert_eq!(new[0], set(0xB2, &[4, 0xC6, 0xEB, 0xEA, 0x15]));
        assert_eq!(new[1], set(0xC2, &[4, 255, 1, 2, 3]));
        assert_eq!(new[2], set(0xC4, &[4, 255, 1, 2, 3]));
        assert_eq!(new[3], set(0xC0, &[9, 1, 1, 1, 1, 255, 255, 255, 255, 1]));
        assert_eq!(paint(Evga3, &[1, 3], false, COLOR).len(), 2);
    }
    #[test]
    fn palit_galax_pny_and_colorful_colors() {
        assert_eq!(paint(Palit1, &[], false, COLOR)[3], set(6, &[255]));
        let palit = paint(Palit2, &[], true, COLOR);
        assert_eq!(palit[..2], [set(0xE0, &[0]), set(0x60, &[1])]);
        for color in [set(0x6C, &[1]), set(0x6D, &[2]), set(0x6E, &[3])] {
            assert!(palit.contains(&color));
        }
        assert_eq!(
            paint(Galax1, &[], true, COLOR)[..2],
            [set(5, &[0]), set(6, &[1])]
        );
        assert_eq!(paint(Galax2, &[], true, COLOR)[1], set(0x30, &[1]));
        assert_eq!(
            paint(Pny, &[0x201], false, COLOR),
            [set(2, &[6, 255, 1, 0, 1, 2, 3])]
        );
        assert_eq!(
            paint(PnyEpicX, &[0x417], false, COLOR),
            [set(4, &[9, 255, 0x17, 0, 1, 2, 3])]
        );
        // The last two bytes are the sum of the others.
        assert_eq!(
            paint(Colorful, &[], false, COLOR),
            [raw(&[0xAA, 0xEF, 0x12, 3, 1, 255, 1, 2, 3, 0xB4, 2])]
        );
        let each = &paint(Colorful2, &[], false, COLOR)[0].1;
        assert_eq!(each.len(), 122);
        assert_eq!(each[..9], [0xAA, 0xEF, 1, 4, 0x88, 0x26, 1, 2, 3]);
        assert_eq!(each[117..120], COLOR);
        assert_eq!(
            paint(ColorfulTuring, &[], false, COLOR),
            [raw(&[8, 0, 0x20, 0x10, 1, 2, 3, 0xC1])]
        );
        assert_eq!(
            paint(Asrock, &[6, 7], false, COLOR),
            [raw(&[0x10, 0, 6, 0x11, 1, 2, 3, 0x80, 255, 0, 0x1A, 0])]
        );
    }
    #[test]
    fn zotac_looks() {
        // Turned on first, then the look for an idle and for a busy card.
        let mut on = vec![0; 21];
        on[..2].copy_from_slice(&[0xA0, 1]);
        let mut idle = on.clone();
        idle[6..13].copy_from_slice(&[2, 0, 1, 2, 3, 50, 100]);
        idle[15] = 1;
        let mut busy = idle.clone();
        busy[5] = 1;
        assert_eq!(
            play(Zotac2, &[2], look(Effect::Solid)),
            [(None, on), (None, idle), (None, busy)]
        );
        assert_eq!(play(Zotac2, &[2], look(Effect::Cycle))[1].1[7], 2);
        assert_eq!(zotac_zone("N612E-1011"), Some(2)); // RTX 3090 Trinity
        assert_eq!(zotac_zone("N618A-1015"), Some(5));
        assert_eq!(zotac_zone("N999X-0000"), None);
        assert_eq!(
            play(ZotacTuring, &[], look(Effect::Breathing)),
            [raw(&[0xA0, 0, 3, 1, 2, 3, 0, 5])]
        );
        let new = play(ZotacBlackwell, &[0, 1], look(Effect::Solid));
        assert_eq!(new.len(), 34);
        assert_eq!(new[1], set(0x21, &[0]));
        assert_eq!(new[2], set(0x22, &[1]));
        assert_eq!(new[9], set(0x29, &[100]));
        assert_eq!((&new[16], &new[33]), (&set(0x17, &[1]), &set(0x17, &[1])));
        assert_eq!(new[18], set(0x21, &[1]));
        let manli = &play(Manli, &[], look(Effect::Solid))[0];
        assert_eq!((manli.0, manli.1.len()), (Some(0xA0), 30));
        assert_eq!(manli.1[..12], [1, 0, 0, 0, 0, 0, 0, 1, 2, 3, 50, 100]);
    }
    #[test]
    fn sapphire_and_powercolor_looks() {
        assert_eq!(
            play(Sapphire1, &[], look(Effect::Solid)),
            [
                set(0, &[4]),
                set(1, &[0]),
                set(3, &[1]),
                set(4, &[2]),
                set(5, &[3])
            ]
        );
        assert_eq!(
            play(Sapphire3, &[], look(Effect::Solid)),
            [
                set(0x0F, &[0]),
                set(0x1A, &[1]),
                set(0x1B, &[2]),
                set(0x1C, &[3]),
                set(0x10, &[6])
            ]
        );
        assert_eq!(
            play(Sapphire3, &[], look(Effect::Cycle)),
            [set(0x0F, &[0]), set(0x13, &[16]), set(0x10, &[2])]
        );
        assert_eq!(
            play(RedDevil1, &[], look(Effect::Breathing)),
            [set(0x12, &[0; 3]), set(1, &[2, 255, 50]), set(0x0E, &COLOR)]
        );
        // Without a color, the brightness is up to the card.
        assert_eq!(
            play(RedDevil2, &[], look(Effect::Cycle))[1],
            set(1, &[6, 204, 128])
        );
    }
    #[test]
    fn every_chip_shows_something() {
        for chip in ALL.into_iter().chain(ZOTAC) {
            assert!(!everything(chip).is_empty(), "{chip:?}");
            assert_eq!(chip.saves(), !chip.effects().is_empty(), "{chip:?}");
        }
    }
    #[test]
    fn nothing_is_saved_to_the_card() {
        for chip in ALL.into_iter().chain(ZOTAC) {
            for (register, bytes) in everything(chip) {
                // Byte by byte, a color can look like any command.
                if matches!(chip, Fusion2 | Fusion2Long) {
                    continue;
                }
                let command = register.unwrap_or(bytes[0]);
                let saves: &[u8] = match chip {
                    Fusion2Zones | Blackwell => &[0xAA, 0x13],
                    Msi | Msi2 => &[0x3F],
                    Aura => &[0x0E],
                    Asrock => &[0x12],
                    ColorfulTuring => &[0x88, 0x85],
                    Evga1 | EvgaGp102 | Evga2 => &[0x1F, 0x23],
                    Evga3 => &[0x90],
                    Galax2 => &[0x40],
                    _ => &[],
                };
                assert!(!saves.contains(&command), "{chip:?}");
                // The newer ASUS chip saves when 0xAA goes to where a change is applied.
                assert!(chip != Ene || bytes != [0xAA]);
            }
        }
    }
}
