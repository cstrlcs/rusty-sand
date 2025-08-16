use rand::random;

fn hue_to_rgb(low: f32, high: f32, mut hue: f32) -> u8 {
    if hue < 0.0 {
        hue += 1.0;
    } else if hue > 1.0 {
        hue -= 1.0;
    }

    let value = match hue {
        hue if hue < 1.0 / 6.0 => low + (high - low) * 6.0 * hue,
        hue if hue < 1.0 / 2.0 => high,
        hue if hue < 2.0 / 3.0 => low + (high - low) * (2.0 / 3.0 - hue) * 6.0,
        _ => low,
    };

    (value * 255.0) as u8
}

fn get_rgb(hsl: (i32, f32, f32)) -> [u8; 3] {
    let (h, s, l) = hsl;

    let high = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };

    let low = 2.0 * l - high;
    let hue = h as f32 / 360.0;

    let r = hue_to_rgb(low, high, hue + 1.0 / 3.0);
    let g = hue_to_rgb(low, high, hue);
    let b = hue_to_rgb(low, high, hue - 1.0 / 3.0);

    [r, g, b]
}

#[derive(Clone, Copy)]
pub struct Color {
    hsl: (i32, f32, f32),
    rgb: [u8; 3],
    a: u8,
}

impl Color {
    pub fn new(hsla: (i32, f32, f32, f32)) -> Self {
        let (h, s, l, a) = hsla;
        let hsl = (h, s, l);
        let rgb = get_rgb(hsl);
        let a = (a * 255.0) as u8;

        Self { hsl, rgb, a }
    }

    pub fn modify(&mut self) {
        let (h, mut s, mut l) = self.hsl;

        s -= random::<f32>() / 5.0;
        l -= 0.1 - (random::<f32>() / 5.0);

        self.hsl = (h, s, l);
        self.update();
    }

    pub fn get_color(&self) -> [u8; 4] {
        [self.rgb[0], self.rgb[1], self.rgb[2], self.a]
    }

    fn update(&mut self) {
        self.rgb = get_rgb(self.hsl);
    }
}
