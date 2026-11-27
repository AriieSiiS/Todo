//! Color en HSV y en texto hexadecimal, con las mismas cuentas que
//! `HSVColor` de Flutter y `_hexFromColorValue` / `_tryParseHexColor`.

/// Tono (0–360), saturación y valor (0–1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub tono: f32,
    pub saturacion: f32,
    pub valor: f32,
}

impl Hsv {
    /// `HSVColor.fromColor`.
    pub fn de_argb(argb: u32) -> Self {
        let canal = |desplazamiento: u32| ((argb >> desplazamiento) & 0xFF) as f32 / 255.0;
        let (r, g, b) = (canal(16), canal(8), canal(0));
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let tono = if max == 0.0 || delta == 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let saturacion = if max == 0.0 { 0.0 } else { delta / max };
        Self { tono, saturacion, valor: max }
    }

    /// `HSVColor.toColor`, opaco.
    pub fn a_argb(self) -> u32 {
        let croma = self.saturacion * self.valor;
        let secundario = croma * (1.0 - ((self.tono / 60.0).rem_euclid(2.0) - 1.0).abs());
        let ajuste = self.valor - croma;
        let (r, g, b) = match self.tono {
            t if t < 60.0 => (croma, secundario, 0.0),
            t if t < 120.0 => (secundario, croma, 0.0),
            t if t < 180.0 => (0.0, croma, secundario),
            t if t < 240.0 => (0.0, secundario, croma),
            t if t < 300.0 => (secundario, 0.0, croma),
            _ => (croma, 0.0, secundario),
        };
        let canal = |c: f32| (((c + ajuste) * 255.0).round() as u32).min(255);
        0xFF00_0000 | canal(r) << 16 | canal(g) << 8 | canal(b)
    }
}

/// `#RRGGBB` en mayúsculas.
pub fn hex(argb: u32) -> String {
    format!("#{:06X}", argb & 0x00FF_FFFF)
}

/// Seis cifras hexadecimales, con o sin `#`; opaco.
pub fn leer_hex(texto: &str) -> Option<u32> {
    let limpio = texto.trim().replace('#', "");
    if limpio.chars().count() != 6 {
        return None;
    }
    u32::from_str_radix(&limpio, 16).ok().map(|v| 0xFF00_0000 | v)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        for color in [0xFF9A_AF7E, 0xFF70_835D, 0xFF92_A4D8, 0xFFE7_BE63, 0xFF00_0000, 0xFFFF_FFFF, 0xFFB9_BEC6] {
            assert_eq!(Hsv::de_argb(color).a_argb(), color, "{}", hex(color));
        }
    }

    #[test]
    fn texto() {
        assert_eq!(hex(0xFF9A_AF7E), "#9AAF7E");
        assert_eq!(leer_hex(" #9aaf7e"), Some(0xFF9A_AF7E));
        assert_eq!(leer_hex("9AAF7"), None);
        assert_eq!(leer_hex("zzzzzz"), None);
    }

    #[test]
    fn tono_del_verde() {
        let hsv = Hsv::de_argb(0xFF9A_AF7E);
        assert!((hsv.tono - 85.7).abs() < 0.1);
    }
}
