//! Compressor and Converter (AWL_130.md): units, currency maths, the
//! compression estimate, output names and the tool layout inside the
//! app-search section. No I/O here; the app does files, zip, WIC and HTTP.

// ---------------------------------------------------------------- units

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Length,
    Weight,
    Temperature,
    Speed,
    Volume,
    Area,
    Data,
    Time,
}
pub const CATEGORIES: [Category; 8] = [
    Category::Length,
    Category::Weight,
    Category::Temperature,
    Category::Speed,
    Category::Volume,
    Category::Area,
    Category::Data,
    Category::Time,
];
/// A unit: base value = amount × factor + offset (the base is metre, kg,
/// kelvin, m/s, litre, m², byte or second).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub name: &'static str,
    pub symbol: &'static str,
    /// Lower-case names typed in free text ("5 km to mi").
    pub aliases: &'static [&'static str],
    pub factor: f64,
    pub offset: f64,
}
const fn u(
    name: &'static str,
    symbol: &'static str,
    aliases: &'static [&'static str],
    factor: f64,
) -> Unit {
    Unit {
        name,
        symbol,
        aliases,
        factor,
        offset: 0.,
    }
}
const LENGTH: &[Unit] = &[
    u(
        "Millimetres",
        "mm",
        &[
            "mm",
            "millimeter",
            "millimeters",
            "millimetre",
            "millimetres",
        ],
        0.001,
    ),
    u(
        "Centimetres",
        "cm",
        &[
            "cm",
            "centimeter",
            "centimeters",
            "centimetre",
            "centimetres",
        ],
        0.01,
    ),
    u(
        "Metres",
        "m",
        &["m", "meter", "meters", "metre", "metres"],
        1.,
    ),
    u(
        "Kilometres",
        "km",
        &[
            "km",
            "kilometer",
            "kilometers",
            "kilometre",
            "kilometres",
            "kms",
        ],
        1000.,
    ),
    u("Inches", "in", &["inch", "inches", "\""], 0.0254),
    u("Feet", "ft", &["ft", "foot", "feet", "'"], 0.3048),
    u("Yards", "yd", &["yd", "yard", "yards"], 0.9144),
    u("Miles", "mi", &["mi", "mile", "miles"], 1609.344),
    u(
        "Nautical miles",
        "nmi",
        &["nmi", "nautical mile", "nautical miles"],
        1852.,
    ),
];
const WEIGHT: &[Unit] = &[
    u("Milligrams", "mg", &["mg", "milligram", "milligrams"], 1e-6),
    u("Grams", "g", &["g", "gram", "grams", "gr"], 0.001),
    u(
        "Kilograms",
        "kg",
        &["kg", "kilogram", "kilograms", "kilo", "kilos", "kgs"],
        1.,
    ),
    u(
        "Tonnes",
        "t",
        &["t", "tonne", "tonnes", "metric ton", "metric tons"],
        1000.,
    ),
    u("Ounces", "oz", &["oz", "ounce", "ounces"], 0.028349523125),
    u(
        "Pounds",
        "lb",
        &["lb", "lbs", "pound", "pounds"],
        0.45359237,
    ),
    u("Stone", "st", &["st", "stone", "stones"], 6.35029318),
];
const TEMPERATURE: &[Unit] = &[
    Unit {
        name: "Celsius",
        symbol: "°C",
        aliases: &["c", "°c", "celsius", "centigrade", "degc"],
        factor: 1.,
        offset: 273.15,
    },
    Unit {
        name: "Fahrenheit",
        symbol: "°F",
        aliases: &["f", "°f", "fahrenheit", "degf"],
        factor: 5. / 9.,
        offset: 273.15 - 32. * 5. / 9.,
    },
    Unit {
        name: "Kelvin",
        symbol: "K",
        aliases: &["k", "kelvin"],
        factor: 1.,
        offset: 0.,
    },
];
const SPEED: &[Unit] = &[
    u(
        "Metres per second",
        "m/s",
        &["m/s", "mps", "meters per second", "metres per second"],
        1.,
    ),
    u(
        "Kilometres per hour",
        "km/h",
        &[
            "km/h",
            "kmh",
            "kph",
            "kmph",
            "kilometers per hour",
            "kilometres per hour",
        ],
        1. / 3.6,
    ),
    u(
        "Miles per hour",
        "mph",
        &["mph", "mi/h", "miles per hour"],
        0.44704,
    ),
    u("Knots", "kn", &["kn", "kt", "knot", "knots"], 1852. / 3600.),
    u(
        "Feet per second",
        "ft/s",
        &["ft/s", "fps", "feet per second"],
        0.3048,
    ),
];
const VOLUME: &[Unit] = &[
    u(
        "Millilitres",
        "mL",
        &[
            "ml",
            "milliliter",
            "milliliters",
            "millilitre",
            "millilitres",
        ],
        0.001,
    ),
    u(
        "Litres",
        "L",
        &["l", "liter", "liters", "litre", "litres"],
        1.,
    ),
    u(
        "Cubic metres",
        "m³",
        &[
            "m3",
            "m³",
            "cubic meter",
            "cubic meters",
            "cubic metre",
            "cubic metres",
        ],
        1000.,
    ),
    u(
        "Teaspoons (US)",
        "tsp",
        &["tsp", "teaspoon", "teaspoons"],
        0.00492892159375,
    ),
    u(
        "Tablespoons (US)",
        "tbsp",
        &["tbsp", "tablespoon", "tablespoons"],
        0.01478676478125,
    ),
    u(
        "Fluid ounces (US)",
        "fl oz",
        &["fl oz", "floz", "fluid ounce", "fluid ounces"],
        0.0295735295625,
    ),
    u("Cups (US)", "cup", &["cup", "cups"], 0.2365882365),
    u("Pints (US)", "pt", &["pt", "pint", "pints"], 0.473176473),
    u("Quarts (US)", "qt", &["qt", "quart", "quarts"], 0.946352946),
    u(
        "Gallons (US)",
        "gal",
        &["gal", "gallon", "gallons"],
        3.785411784,
    ),
];
const AREA: &[Unit] = &[
    u("Square centimetres", "cm²", &["cm2", "cm²", "sq cm"], 1e-4),
    u(
        "Square metres",
        "m²",
        &[
            "m2",
            "m²",
            "sq m",
            "square meter",
            "square meters",
            "square metre",
            "square metres",
        ],
        1.,
    ),
    u("Square kilometres", "km²", &["km2", "km²", "sq km"], 1e6),
    u("Hectares", "ha", &["ha", "hectare", "hectares"], 1e4),
    u("Square inches", "in²", &["in2", "in²", "sq in"], 0.00064516),
    u(
        "Square feet",
        "ft²",
        &["ft2", "ft²", "sq ft", "square foot", "square feet"],
        0.09290304,
    ),
    u("Square yards", "yd²", &["yd2", "yd²", "sq yd"], 0.83612736),
    u("Acres", "ac", &["ac", "acre", "acres"], 4046.8564224),
    u(
        "Square miles",
        "mi²",
        &["mi2", "mi²", "sq mi", "square mile", "square miles"],
        2589988.110336,
    ),
];
const DATA: &[Unit] = &[
    u("Bits", "bit", &["bit", "bits"], 0.125),
    u("Bytes", "B", &["b", "byte", "bytes"], 1.),
    u("Kilobytes", "KB", &["kb", "kilobyte", "kilobytes"], 1e3),
    u("Megabytes", "MB", &["mb", "megabyte", "megabytes"], 1e6),
    u("Gigabytes", "GB", &["gb", "gigabyte", "gigabytes"], 1e9),
    u("Terabytes", "TB", &["tb", "terabyte", "terabytes"], 1e12),
    u("Kibibytes", "KiB", &["kib", "kibibyte", "kibibytes"], 1024.),
    u(
        "Mebibytes",
        "MiB",
        &["mib", "mebibyte", "mebibytes"],
        1048576.,
    ),
    u(
        "Gibibytes",
        "GiB",
        &["gib", "gibibyte", "gibibytes"],
        1073741824.,
    ),
    u(
        "Tebibytes",
        "TiB",
        &["tib", "tebibyte", "tebibytes"],
        1099511627776.,
    ),
];
const TIME: &[Unit] = &[
    u(
        "Milliseconds",
        "ms",
        &["ms", "millisecond", "milliseconds"],
        0.001,
    ),
    u(
        "Seconds",
        "s",
        &["s", "sec", "secs", "second", "seconds"],
        1.,
    ),
    u("Minutes", "min", &["min", "mins", "minute", "minutes"], 60.),
    u("Hours", "h", &["h", "hr", "hrs", "hour", "hours"], 3600.),
    u("Days", "d", &["d", "day", "days"], 86400.),
    u("Weeks", "wk", &["wk", "week", "weeks"], 604800.),
    u("Years", "yr", &["yr", "yrs", "year", "years"], 31557600.),
];
impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Self::Length => "Length",
            Self::Weight => "Weight",
            Self::Temperature => "Temperature",
            Self::Speed => "Speed",
            Self::Volume => "Volume",
            Self::Area => "Area",
            Self::Data => "Data",
            Self::Time => "Time",
        }
    }
    pub fn units(self) -> &'static [Unit] {
        match self {
            Self::Length => LENGTH,
            Self::Weight => WEIGHT,
            Self::Temperature => TEMPERATURE,
            Self::Speed => SPEED,
            Self::Volume => VOLUME,
            Self::Area => AREA,
            Self::Data => DATA,
            Self::Time => TIME,
        }
    }
    /// The From and To units a category opens with.
    pub fn defaults(self) -> (usize, usize) {
        match self {
            Self::Length => (3, 7),      // km → mi
            Self::Weight => (2, 5),      // kg → lb
            Self::Temperature => (0, 1), // °C → °F
            Self::Speed => (1, 2),       // km/h → mph
            Self::Volume => (1, 9),      // L → gal
            Self::Area => (1, 5),        // m² → ft²
            Self::Data => (4, 3),        // GB → MB
            Self::Time => (3, 2),        // h → min
        }
    }
}
/// `amount` in `from` expressed in `to` (indices into `category.units()`).
pub fn convert(category: Category, amount: f64, from: usize, to: usize) -> f64 {
    let units = category.units();
    let (a, b) = (units[from], units[to]);
    if from == to {
        return amount;
    }
    let base = amount * a.factor + a.offset;
    (base - b.offset) / b.factor
}
/// The unit typed as `name` (lower case), if any.
pub fn find_unit(name: &str) -> Option<(Category, usize)> {
    let name = name.trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    CATEGORIES.iter().find_map(|&c| {
        c.units()
            .iter()
            .position(|u| u.aliases.contains(&name.as_str()))
            .map(|i| (c, i))
    })
}
/// What the search box holds in the Units tab.
#[derive(Clone, Debug, PartialEq)]
pub enum Typed {
    Empty,
    /// Just a number: use the chosen units.
    Amount(f64),
    /// "5 km" or "5 km to mi": the units come from the text.
    Units {
        amount: f64,
        category: Category,
        from: usize,
        to: Option<usize>,
    },
    /// Two units that can't be converted ("5 km to kg").
    Mismatch(String),
    /// Not a number or a conversion.
    Invalid,
}
/// A leading number ("1,234.5", "-3", ".5", "2e3") and the rest.
pub fn leading_number(s: &str) -> Option<(f64, &str)> {
    let s = s.trim_start();
    let mut end = 0;
    let bytes = s.as_bytes();
    let mut seen_digit = false;
    let mut seen_e = false;
    while end < bytes.len() {
        let c = bytes[end] as char;
        let ok = c.is_ascii_digit()
            || c == '.'
            || c == ','
            || ((c == '-' || c == '+')
                && (end == 0 || matches!(bytes[end - 1] as char, 'e' | 'E')))
            || ((c == 'e' || c == 'E')
                && seen_digit
                && !seen_e
                && bytes
                    .get(end + 1)
                    .is_some_and(|n| n.is_ascii_digit() || *n == b'-' || *n == b'+'));
        if !ok {
            break;
        }
        seen_digit |= c.is_ascii_digit();
        seen_e |= c == 'e' || c == 'E';
        end += 1;
    }
    if !seen_digit {
        return None;
    }
    let number: String = s[..end].chars().filter(|c| *c != ',').collect();
    let v: f64 = number.parse().ok()?;
    v.is_finite().then_some((v, &s[end..]))
}
pub fn parse_units(text: &str) -> Typed {
    let lower = text.trim().to_lowercase();
    if lower.is_empty() {
        return Typed::Empty;
    }
    let Some((amount, rest)) = leading_number(&lower) else {
        return Typed::Invalid;
    };
    let rest = rest.trim();
    if rest.is_empty() {
        return Typed::Amount(amount);
    }
    let pair = |from: &str, to: &str| -> Option<Typed> {
        let (fc, fi) = find_unit(from)?;
        if to.trim().is_empty() {
            return Some(Typed::Units {
                amount,
                category: fc,
                from: fi,
                to: None,
            });
        }
        let (tc, ti) = find_unit(to)?;
        Some(if fc == tc {
            Typed::Units {
                amount,
                category: fc,
                from: fi,
                to: Some(ti),
            }
        } else {
            Typed::Mismatch(format!(
                "Can't convert {} to {}",
                fc.units()[fi].symbol,
                tc.units()[ti].symbol
            ))
        })
    };
    for sep in [" to ", " in ", " into ", "->", "→", " > ", " = "] {
        if let Some((a, b)) = rest.split_once(sep) {
            return pair(a, b).unwrap_or(Typed::Invalid);
        }
    }
    // "3.5 lb kg" or "5 km": try each split of the words.
    let words: Vec<&str> = rest.split_whitespace().collect();
    if let Some(t) = pair(&words.join(" "), "") {
        return t;
    }
    for k in 1..words.len() {
        if let Some(t) = pair(&words[..k].join(" "), &words[k..].join(" ")) {
            return t;
        }
    }
    Typed::Invalid
}
/// A number with up to 6 significant digits (thousands grouped).
pub fn format_amount(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v == 0. {
        return "0".into();
    }
    let a = v.abs();
    if !(1e-6..1e15).contains(&a) {
        let s = format!("{a:.4e}");
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let m = m.trim_end_matches('0').trim_end_matches('.');
        return format!("{}{m}e{e}", if v < 0. { "-" } else { "" });
    }
    let digits = a.log10().floor() as i32 + 1;
    let decimals = (6 - digits).clamp(0, 12) as usize;
    let s = format!("{a:.decimals$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s
    };
    format!("{}{}", if v < 0. { "-" } else { "" }, group(&s))
}
/// "1234567.5" → "1,234,567.5".
fn group(s: &str) -> String {
    let (int, frac) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    let mut out = String::new();
    for (n, c) in int.chars().enumerate() {
        if n > 0 && (int.len() - n) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}

// ---------------------------------------------------------------- currency

/// ExchangeRate-API's open rates, EUR base (AWL_134; owner choice
/// 2026-12-08). The path holds only the fixed base and there is no query
/// string: nothing about the user is sent, not even the chosen currencies.
pub const RATES_URL: &str = "https://open.er-api.com/v6/latest/EUR";
/// The credit line ExchangeRate-API's terms ask for.
pub const RATES_CREDIT: &str = "Rates by ExchangeRate-API";
/// Rates older than this are fetched again when the Currency tab shows.
pub const RATES_STALE: u64 = 6 * 3600;
pub fn rates_stale(fetched: Option<u64>, now: u64) -> bool {
    fetched.is_none_or(|t| now.saturating_sub(t) >= RATES_STALE)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Rates {
    /// The day the rates were published ("2026-12-07").
    pub date: String,
    /// Units of each currency per 1 EUR, sorted by code; EUR is 1.
    pub rates: Vec<(String, f64)>,
}
impl Rates {
    /// Sorted, EUR added, non-finite or non-positive rates dropped.
    pub fn new(date: String, mut rates: Vec<(String, f64)>) -> Self {
        rates.retain(|(c, r)| c.len() == 3 && r.is_finite() && *r > 0.);
        if !rates.iter().any(|(c, _)| c == "EUR") {
            rates.push(("EUR".into(), 1.));
        }
        rates.sort_by(|a, b| a.0.cmp(&b.0));
        rates.dedup_by(|a, b| a.0 == b.0);
        Self { date, rates }
    }
    pub fn index(&self, code: &str) -> Option<usize> {
        self.rates.iter().position(|(c, _)| c == code)
    }
    pub fn convert(&self, amount: f64, from: usize, to: usize) -> Option<f64> {
        let a = self.rates.get(from)?.1;
        let b = self.rates.get(to)?.1;
        Some(amount * b / a)
    }
}
pub fn currency_name(code: &str) -> &'static str {
    match code {
        "AED" => "UAE dirham",
        "ARS" => "Argentine peso",
        "AUD" => "Australian dollar",
        "BDT" => "Bangladeshi taka",
        "CLP" => "Chilean peso",
        "COP" => "Colombian peso",
        "DZD" => "Algerian dinar",
        "EGP" => "Egyptian pound",
        "ETB" => "Ethiopian birr",
        "GHS" => "Ghanaian cedi",
        "IQD" => "Iraqi dinar",
        "IRR" => "Iranian rial",
        "JMD" => "Jamaican dollar",
        "KES" => "Kenyan shilling",
        "KWD" => "Kuwaiti dinar",
        "KZT" => "Kazakhstani tenge",
        "LKR" => "Sri Lankan rupee",
        "MAD" => "Moroccan dirham",
        "NGN" => "Nigerian naira",
        "NPR" => "Nepalese rupee",
        "PEN" => "Peruvian sol",
        "PKR" => "Pakistani rupee",
        "QAR" => "Qatari riyal",
        "RUB" => "Russian ruble",
        "RWF" => "Rwandan franc",
        "SAR" => "Saudi riyal",
        "TWD" => "New Taiwan dollar",
        "TZS" => "Tanzanian shilling",
        "UAH" => "Ukrainian hryvnia",
        "UGX" => "Ugandan shilling",
        "VND" => "Vietnamese dong",
        "XAF" => "Central African CFA franc",
        "XOF" => "West African CFA franc",
        "ZMW" => "Zambian kwacha",
        "BGN" => "Bulgarian lev",
        "BRL" => "Brazilian real",
        "CAD" => "Canadian dollar",
        "CHF" => "Swiss franc",
        "CNY" => "Chinese yuan",
        "CZK" => "Czech koruna",
        "DKK" => "Danish krone",
        "EUR" => "Euro",
        "GBP" => "British pound",
        "HKD" => "Hong Kong dollar",
        "HUF" => "Hungarian forint",
        "IDR" => "Indonesian rupiah",
        "ILS" => "Israeli shekel",
        "INR" => "Indian rupee",
        "ISK" => "Icelandic króna",
        "JPY" => "Japanese yen",
        "KRW" => "South Korean won",
        "MXN" => "Mexican peso",
        "MYR" => "Malaysian ringgit",
        "NOK" => "Norwegian krone",
        "NZD" => "New Zealand dollar",
        "PHP" => "Philippine peso",
        "PLN" => "Polish złoty",
        "RON" => "Romanian leu",
        "SEK" => "Swedish krona",
        "SGD" => "Singapore dollar",
        "THB" => "Thai baht",
        "TRY" => "Turkish lira",
        "USD" => "US dollar",
        "ZAR" => "South African rand",
        _ => "",
    }
}
/// Money: two decimals (more for tiny amounts), thousands grouped.
pub fn format_money(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let a = v.abs();
    let decimals = if a != 0. && a < 0.01 { 6 } else { 2 };
    let s = format!("{a:.decimals$}");
    format!("{}{}", if v < 0. { "-" } else { "" }, group(&s))
}

// ---------------------------------------------------------------- compressor

/// Files up to this size are compressed whole for the estimate.
pub const SAMPLE_WHOLE: u64 = 4 * 1024 * 1024;
/// Larger files: this many slices of `SAMPLE_LEN`, spread evenly.
pub const SAMPLES: u64 = 16;
pub const SAMPLE_LEN: u64 = 256 * 1024;
pub const LEVEL_MIN: u32 = 1;
pub const LEVEL_MAX: u32 = 9;
pub const LEVEL_DEFAULT: u32 = 6;
/// The (offset, length) slices read for an estimate of a `size`-byte file.
pub fn sample_slices(size: u64) -> Vec<(u64, u64)> {
    if size <= SAMPLE_WHOLE {
        return vec![(0, size)];
    }
    (0..SAMPLES)
        .map(|i| ((size - SAMPLE_LEN) * i / (SAMPLES - 1), SAMPLE_LEN))
        .collect()
}
/// The estimated zip size: the slices' compression ratio applied to the
/// whole file, plus the zip's own headers (`overhead`).
pub fn estimate(size: u64, raw: u64, compressed: u64, overhead: u64) -> u64 {
    if raw == 0 {
        return overhead;
    }
    (size as f64 * compressed as f64 / raw as f64).round() as u64 + overhead
}
/// Zip bytes around one stored entry named with `name_len` bytes: local
/// header (30) and central entry (46), each with the name, and the end
/// record (22).
pub fn zip_overhead(name_len: u64) -> u64 {
    30 + 46 + 22 + 2 * name_len
}
/// Extensions whose contents are already compressed.
pub fn already_compressed(extension: &str) -> bool {
    const LIST: &[&str] = &[
        "jpg", "jpeg", "png", "gif", "webp", "heic", "heif", "avif", "mp3", "aac", "m4a", "ogg",
        "opus", "flac", "mp4", "m4v", "mkv", "mov", "avi", "webm", "wmv", "zip", "7z", "rar", "gz",
        "tgz", "bz2", "xz", "zst", "cab", "docx", "xlsx", "pptx", "odt", "ods", "odp", "epub",
        "jar", "apk", "msix", "appx", "pdf",
    ];
    LIST.contains(&extension.to_ascii_lowercase().as_str())
}
/// AWL_159: what Compress does with a file: re-encode a video or a
/// picture smaller, or zip anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Image,
    Other,
}
/// The kind for a file extension (any case). GIF and ICO stay zipped (a
/// re-encode would lose animation or icon sizes).
pub fn media_kind(extension: &str) -> MediaKind {
    const VIDEO: &[&str] = &[
        "mp4", "m4v", "mov", "wmv", "avi", "mkv", "webm", "3gp", "3g2", "mpg", "mpeg", "ts",
        "mts", "m2ts",
    ];
    const IMAGE: &[&str] = &[
        "jpg", "jpeg", "jpe", "jfif", "png", "bmp", "tif", "tiff", "webp", "heic", "heif",
    ];
    let e = extension.to_ascii_lowercase();
    if VIDEO.contains(&e.as_str()) {
        MediaKind::Video
    } else if IMAGE.contains(&e.as_str()) {
        MediaKind::Image
    } else {
        MediaKind::Other
    }
}
/// AWL_159: how a video is re-encoded (H.264 + AAC in MP4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoPlan {
    /// Output picture size (even numbers, never larger than the source).
    pub width: u32,
    pub height: u32,
    /// H.264 bits a second.
    pub video_bps: u32,
    /// AAC bytes a second (12 000 = 96 kbit/s, 16 000 = 128 kbit/s).
    pub audio_bytes: u32,
}
/// The lowest video bitrate Compress aims for.
pub const VIDEO_MIN_BPS: u32 = 150_000;
/// The share of the source's video bitrate kept at `level`: 85 % at 1
/// down to 15 % at 9.
pub fn video_keep(level: u32) -> f64 {
    let l = level.clamp(LEVEL_MIN, LEVEL_MAX) as f64;
    0.85 - (l - 1.) * 0.0875
}
/// The shorter side's limit at `level`: none up to 5, then 1080, 1080,
/// 720, 480.
pub fn video_short_side(level: u32) -> Option<u32> {
    match level {
        0..=5 => None,
        6 | 7 => Some(1080),
        8 => Some(720),
        _ => Some(480),
    }
}
/// `n` rounded to an even number, at least 2.
fn even(n: f64) -> u32 {
    ((n / 2.).round() as u32 * 2).max(2)
}
/// The plan for a `width`×`height` source whose video runs at
/// `source_bps` bits a second.
pub fn video_plan(level: u32, width: u32, height: u32, source_bps: f64) -> VideoPlan {
    let short = width.min(height).max(1) as f64;
    let scale = video_short_side(level).map_or(1., |cap| (cap as f64 / short).min(1.));
    let (w, h) = (even(width as f64 * scale), even(height as f64 * scale));
    let area = (w as f64 * h as f64) / (width.max(1) as f64 * height.max(1) as f64);
    let bps = source_bps.max(0.) * video_keep(level) * area.min(1.).sqrt();
    VideoPlan {
        width: w,
        height: h,
        video_bps: bps.clamp(VIDEO_MIN_BPS as f64, 40_000_000.) as u32,
        audio_bytes: if level <= 4 { 16_000 } else { 12_000 },
    }
}
/// The source's video bitrate from its file size and length (100 ns
/// units), less `audio_bps` for its sound.
pub fn source_video_bps(bytes: u64, duration: i64, audio_bps: f64) -> f64 {
    let secs = duration as f64 / 1e7;
    if secs <= 0. {
        return 0.;
    }
    (bytes as f64 * 8. / secs - audio_bps).max(VIDEO_MIN_BPS as f64)
}
/// The MP4 size a plan gives for `duration` (100 ns units): the streams
/// plus about 2 % for the container.
pub fn video_estimate(plan: VideoPlan, duration: i64, audio: bool) -> u64 {
    let secs = duration.max(0) as f64 / 1e7;
    let bits = plan.video_bps as f64 + if audio { plan.audio_bytes as f64 * 8. } else { 0. };
    (bits * secs / 8. * 1.02).round() as u64
}
/// AWL_159: the plan that should land a video near `target` bytes: the
/// bitrate that fits (2 % for the container, 96 kbit/s sound), a smaller
/// picture when that bitrate is thin for the size.
pub fn video_plan_for_size(width: u32, height: u32, target: u64, duration: i64, audio: bool) -> VideoPlan {
    let secs = (duration as f64 / 1e7).max(0.1);
    let sound = if audio { 96_000. } else { 0. };
    let bps = (target as f64 * 8. / 1.02 / secs - sound).max(VIDEO_MIN_BPS as f64);
    // Under about 0.04 bit a pixel at 30 frames the picture falls apart:
    // shrink it instead (never below a 240 shorter side).
    let short = width.min(height).max(1) as f64;
    let pixels = bps / (0.04 * 30.);
    let scale = (pixels / (width.max(1) as f64 * height.max(1) as f64)).sqrt().min(1.).max(240. / short).min(1.);
    VideoPlan {
        width: even(width as f64 * scale),
        height: even(height as f64 * scale),
        video_bps: bps.min(40_000_000.) as u32,
        audio_bytes: 12_000,
    }
}
/// AWL_159: a picture's JPEG quality (0..1) and longest-side limit.
pub fn image_plan(level: u32) -> (f32, Option<u32>) {
    let l = level.clamp(LEVEL_MIN, LEVEL_MAX);
    let quality = 0.92 - (l - 1) as f32 * 0.05;
    let side = match l {
        0..=5 => None,
        6 => Some(4096),
        7 => Some(3200),
        8 => Some(2560),
        _ => Some(1920),
    };
    (quality, side)
}
pub fn level_text(level: u32) -> String {
    match level {
        0..=2 => format!("{level} · Fast"),
        3..=6 => format!("{level} · Balanced"),
        _ => format!("{level} · Smallest"),
    }
}
/// Sizes as Explorer shows them (1024-based, KB/MB/GB).
pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} bytes");
    }
    let mut v = bytes as f64;
    let mut unit = "bytes";
    for u in ["KB", "MB", "GB", "TB"] {
        if v < 1024. {
            break;
        }
        v /= 1024.;
        unit = u;
    }
    if v < 100. {
        format!("{v:.1} {unit}")
    } else {
        format!("{v:.0} {unit}")
    }
}
/// `folder\base.ext`, or `base (2).ext`, `(3)` … when taken.
pub fn unique_path(
    folder: &std::path::Path,
    base: &str,
    extension: &str,
    exists: impl Fn(&std::path::Path) -> bool,
) -> std::path::PathBuf {
    let first = folder.join(format!("{base}.{extension}"));
    if !exists(&first) {
        return first;
    }
    (2..)
        .map(|n| folder.join(format!("{base} ({n}).{extension}")))
        .find(|p| !exists(p))
        .unwrap_or(first)
}

// ---------------------------------------------------------------- images

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Bmp,
    Tiff,
}
pub const IMAGE_FORMATS: [ImageFormat; 4] = [
    ImageFormat::Png,
    ImageFormat::Jpeg,
    ImageFormat::Bmp,
    ImageFormat::Tiff,
];
impl ImageFormat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Bmp => "bmp",
            Self::Tiff => "tif",
        }
    }
    /// JPEG and BMP have no transparency: pixels are laid over white.
    pub fn alpha(self) -> bool {
        matches!(self, Self::Png | Self::Tiff)
    }
}
/// The image types offered in the open dialog.
pub const IMAGE_PATTERN: &str = "*.png;*.jpg;*.jpeg;*.jpe;*.jfif;*.bmp;*.gif;*.tif;*.tiff;*.ico;*.webp;*.heic;*.heif;*.jxr;*.wdp";

// ---------------------------------------------------------------- layout

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Compressor,
    Converter,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Units,
    Currency,
    Images,
}
pub const TABS: [Tab; 3] = [Tab::Units, Tab::Currency, Tab::Images];
impl Tab {
    pub fn name(self) -> &'static str {
        match self {
            Self::Units => "Units",
            Self::Currency => "Currency",
            Self::Images => "Images",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    /// Click (or Enter) opens the file dialog.
    File,
    /// Strength slider.
    Slider,
    /// ‹ value › choice.
    Choice,
}
/// A tool open in search, and its tab (Converter only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tool {
    pub kind: ToolKind,
    pub tab: Tab,
}
impl Tool {
    pub fn new(kind: ToolKind) -> Self {
        Self {
            kind,
            tab: Tab::Units,
        }
    }
    pub fn tabs(self) -> bool {
        self.kind == ToolKind::Converter
    }
    pub fn rows(self) -> &'static [RowKind] {
        match (self.kind, self.tab) {
            (ToolKind::Compressor, _) => &[RowKind::File, RowKind::Slider],
            (_, Tab::Units) => &[RowKind::Choice, RowKind::Choice, RowKind::Choice],
            (_, Tab::Currency) => &[RowKind::Choice, RowKind::Choice],
            (_, Tab::Images) => &[RowKind::File, RowKind::Choice],
        }
    }
    pub fn button(self) -> bool {
        self.kind == ToolKind::Compressor || self.tab == Tab::Images
    }
    /// Whether typing goes to the search box (an amount).
    pub fn takes_text(self) -> bool {
        self.kind == ToolKind::Converter && self.tab != Tab::Images
    }
    pub fn title(self) -> &'static str {
        match self.kind {
            ToolKind::Compressor => "Compressor",
            ToolKind::Converter => "Converter",
        }
    }
    /// Keyboard focus stops: the tab row, each row, the button.
    pub fn focus_items(self) -> Vec<Focus> {
        let mut items = Vec::new();
        if self.tabs() {
            items.push(Focus::Tabs);
        }
        items.extend((0..self.rows().len()).map(Focus::Row));
        if self.button() {
            items.push(Focus::Button);
        }
        items
    }
    /// Content height in DIP at full size (title to button).
    pub fn content_height(self) -> f32 {
        TOOL_TITLE
            + if self.tabs() { TOOL_TABS } else { 0. }
            + self.rows().len() as f32 * TOOL_PITCH
            + TOOL_DISPLAY
            + if self.button() { TOOL_BUTTON } else { 0. }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Tabs,
    Row(usize),
    Button,
}
/// Layout bands (DIP): title, tab row, row pitch and height, the display
/// and the button band.
pub const TOOL_TITLE: f32 = 28.;
pub const TOOL_TABS: f32 = 40.;
pub const TOOL_PITCH: f32 = 44.;
pub const TOOL_ROW: f32 = 40.;
pub const TOOL_DISPLAY: f32 = 68.;
pub const TOOL_BUTTON: f32 = 48.;
/// Section height for `tool` given the search's height limit.
pub fn tool_height(tool: Tool, max_height: f32) -> f32 {
    (tool.content_height() + 84.).min(max_height)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolHit {
    Tab(usize),
    /// Previous / next value of a Choice row.
    Prev(usize),
    Next(usize),
    /// A Slider row's track, at `fraction` 0..1 along it.
    Track(usize, f32),
    /// A File row.
    Row(usize),
    Button,
    /// A match in the type-to-find list (AWL_131.md).
    Match(usize),
}
#[derive(Clone, Debug, PartialEq)]
pub struct ToolRow {
    pub kind: RowKind,
    pub rect: [f32; 4],
    /// Choice arrows (NaN otherwise).
    pub prev: [f32; 4],
    pub next: [f32; 4],
    /// Slider rail and its hit area (NaN otherwise).
    pub track: [f32; 4],
    pub track_hit: [f32; 4],
    /// Where the value text goes.
    pub value_rect: [f32; 4],
    /// Filled in by the app.
    pub label: String,
    pub value: String,
    pub fraction: f32,
}
/// The open tool's view (pixels). Texts are filled in by the app.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolView {
    pub tool: Tool,
    pub title: [f32; 4],
    pub tabs: Vec<[f32; 4]>,
    pub rows: Vec<ToolRow>,
    pub display: [f32; 4],
    pub button: Option<[f32; 4]>,
    pub headline: String,
    pub detail: String,
    /// The detail is a warning or an error.
    pub warning: bool,
    pub button_text: String,
    /// 0..1 while a job runs.
    pub progress: Option<f32>,
    pub focus: Focus,
    pub hovered: Option<ToolHit>,
    /// The search box's hint while it is empty.
    pub hint: String,
    /// Type to find (AWL_131.md): the row being searched, the matches
    /// (label and rect, inside `display`) and the highlighted one.
    pub searching: Option<usize>,
    pub matches: Vec<(String, [f32; 4])>,
    pub match_selected: usize,
}
const NAN: [f32; 4] = [f32::NAN; 4];
fn inside(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}
impl ToolView {
    /// Lay `tool` out between `left`..`right` with its content ending at
    /// `bottom` and starting no higher than `top` (DIP), scaled by `scale`.
    pub fn layout(tool: Tool, left: f32, right: f32, top: f32, bottom: f32, scale: f32) -> Self {
        let natural = tool.content_height();
        let k = ((bottom - top) / natural).clamp(0.5, 1.);
        let rect = |r: [f32; 4]| r.map(|v| v * scale);
        let (x0, x1) = (left + 14., right - 14.);
        let mut y = bottom - natural * k;
        let title = rect([left + 24., y, right - 24., y + (TOOL_TITLE - 2.) * k]);
        y += TOOL_TITLE * k;
        let mut tabs = Vec::new();
        if tool.tabs() {
            let n = TABS.len() as f32;
            let gap = 6.;
            let w = (x1 - x0 - gap * (n - 1.)) / n;
            for t in 0..TABS.len() {
                let tx = x0 + t as f32 * (w + gap);
                tabs.push(rect([tx, y, tx + w, y + (TOOL_TABS - 6.) * k]));
            }
            y += TOOL_TABS * k;
        }
        let value_left = left + (right - left) * 0.42;
        let rows = tool
            .rows()
            .iter()
            .enumerate()
            .map(|(n, &kind)| {
                let r = [
                    x0,
                    y + n as f32 * TOOL_PITCH * k,
                    x1,
                    y + (n as f32 * TOOL_PITCH + TOOL_ROW) * k,
                ];
                let (prev, next, track, track_hit, value) = match kind {
                    RowKind::Choice => {
                        let a = [value_left, r[1] + 4. * k, value_left + 32., r[3] - 4. * k];
                        let b = [r[2] - 8. - 32., r[1] + 4. * k, r[2] - 8., r[3] - 4. * k];
                        (a, b, NAN, NAN, [a[2] + 4., r[1], b[0] - 4., r[3]])
                    }
                    RowKind::Slider => {
                        let mid = (r[1] + r[3]) / 2.;
                        let end = r[2] - 108.;
                        let track = [value_left + 8., mid - 3., end, mid + 3.];
                        let hit = [value_left, r[1], end + 8., r[3]];
                        (NAN, NAN, track, hit, [end + 14., r[1], r[2] - 12., r[3]])
                    }
                    RowKind::File => (NAN, NAN, NAN, NAN, [value_left, r[1], r[2] - 14., r[3]]),
                };
                ToolRow {
                    kind,
                    rect: rect(r),
                    prev: rect(prev),
                    next: rect(next),
                    track: rect(track),
                    track_hit: rect(track_hit),
                    value_rect: rect(value),
                    label: String::new(),
                    value: String::new(),
                    fraction: 0.,
                }
            })
            .collect();
        y += tool.rows().len() as f32 * TOOL_PITCH * k;
        let display = rect([x0, y, x1, y + (TOOL_DISPLAY - 4.) * k]);
        y += TOOL_DISPLAY * k;
        let button = tool
            .button()
            .then(|| rect([x0, y, x1, y + (TOOL_BUTTON - 8.) * k]));
        Self {
            tool,
            title,
            tabs,
            rows,
            display,
            button,
            headline: String::new(),
            detail: String::new(),
            warning: false,
            button_text: String::new(),
            progress: None,
            focus: tool.focus_items()[0],
            hovered: None,
            hint: String::new(),
            searching: None,
            matches: Vec::new(),
            match_selected: 0,
        }
    }
    /// Every click target and its hit (Track at its centre).
    pub fn targets(&self) -> Vec<(ToolHit, [f32; 4])> {
        let mut out: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(t, r)| (ToolHit::Tab(t), *r))
            .collect();
        for (n, row) in self.rows.iter().enumerate() {
            match row.kind {
                RowKind::File => out.push((ToolHit::Row(n), row.rect)),
                RowKind::Choice => {
                    out.push((ToolHit::Prev(n), row.prev));
                    out.push((ToolHit::Next(n), row.next));
                }
                RowKind::Slider => out.push((ToolHit::Track(n, 0.5), row.track_hit)),
            }
        }
        if let Some(b) = self.button {
            out.push((ToolHit::Button, b));
        }
        out
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<ToolHit> {
        for (k, (_, r)) in self.matches.iter().enumerate() {
            if inside(*r, x, y) {
                return Some(ToolHit::Match(k));
            }
        }
        for (t, r) in self.tabs.iter().enumerate() {
            if inside(*r, x, y) {
                return Some(ToolHit::Tab(t));
            }
        }
        for (n, row) in self.rows.iter().enumerate() {
            match row.kind {
                RowKind::File if inside(row.rect, x, y) => return Some(ToolHit::Row(n)),
                RowKind::Choice if inside(row.prev, x, y) => return Some(ToolHit::Prev(n)),
                RowKind::Choice if inside(row.next, x, y) => return Some(ToolHit::Next(n)),
                RowKind::Slider if inside(row.track_hit, x, y) => {
                    return Some(ToolHit::Track(n, self.fraction(n, x)));
                }
                _ => {}
            }
        }
        if self.button.is_some_and(|b| inside(b, x, y)) {
            return Some(ToolHit::Button);
        }
        None
    }
    /// Position 0..1 of `x` along slider row `n`'s rail.
    pub fn fraction(&self, n: usize, x: f32) -> f32 {
        let t = self.rows[n].track;
        ((x - t[0]) / (t[2] - t[0]).max(1.)).clamp(0., 1.)
    }
    /// The row under the point (for focus), if any.
    pub fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        self.rows.iter().position(|r| inside(r.rect, x, y))
    }
}
/// Type to find (AWL_131.md): at most this many matches show.
pub const MATCHES: usize = 3;
/// Options of a Choice row: a label and the lower-case names it answers to.
pub type Choice = (String, Vec<String>);
/// Indices of `options` matching `query`, best first: a name equal to it,
/// a name starting with it, a word of a name starting with it, then a name
/// containing it.
/// Ties keep the options' order. An empty query lists every option.
pub fn rank_options(query: &str, options: &[Choice]) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return (0..options.len()).collect();
    }
    let mut ranked: Vec<(u8, usize)> = options
        .iter()
        .enumerate()
        .filter_map(|(i, (label, keys))| {
            let label = label.to_lowercase();
            let names = std::iter::once(label.as_str()).chain(keys.iter().map(String::as_str));
            let mut best = None::<u8>;
            for n in names {
                let r = if n == q {
                    0
                } else if n.starts_with(&q) {
                    1
                } else if n
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| !w.is_empty() && w.starts_with(&q))
                {
                    2
                } else if n.contains(&q) {
                    3
                } else {
                    continue;
                };
                best = Some(best.map_or(r, |b| b.min(r)));
            }
            best.map(|r| (r, i))
        })
        .collect();
    ranked.sort();
    ranked.into_iter().map(|(_, i)| i).collect()
}
/// Up to `n` match rows stacked inside the display rect (pixels).
pub fn match_rects(display: [f32; 4], n: usize, scale: f32) -> Vec<[f32; 4]> {
    if n == 0 {
        return Vec::new();
    }
    let pad = 3. * scale;
    let h = (display[3] - display[1] - pad * 2.) / MATCHES as f32;
    (0..n.min(MATCHES))
        .map(|k| {
            let y = display[1] + pad + k as f32 * h;
            [display[0] + pad, y, display[2] - pad, y + h - 1. * scale]
        })
        .collect()
}
/// The options a Choice row offers, for the Units and Images rows
/// (currencies come from the fetched rates; see the app).
pub fn unit_choices(category: Category) -> Vec<Choice> {
    category
        .units()
        .iter()
        .map(|u| {
            let mut keys: Vec<String> = u.aliases.iter().map(|a| a.to_string()).collect();
            keys.push(u.name.to_lowercase());
            keys.push(u.symbol.to_lowercase());
            (format!("{} ({})", u.name, u.symbol), keys)
        })
        .collect()
}
pub fn category_choices() -> Vec<Choice> {
    CATEGORIES
        .iter()
        .map(|c| (c.name().to_string(), vec![c.name().to_lowercase()]))
        .collect()
}
pub fn format_choices() -> Vec<Choice> {
    IMAGE_FORMATS
        .iter()
        .map(|f| {
            let mut keys = vec![f.name().to_lowercase(), f.extension().to_string()];
            if *f == ImageFormat::Jpeg {
                keys.push("jpeg".into());
            }
            if *f == ImageFormat::Tiff {
                keys.push("tiff".into());
            }
            (f.name().to_string(), keys)
        })
        .collect()
}
pub fn currency_choices(rates: &Rates) -> Vec<Choice> {
    rates
        .rates
        .iter()
        .map(|(code, _)| {
            let name = currency_name(code);
            let label = if name.is_empty() {
                code.clone()
            } else {
                format!("{code} · {name}")
            };
            (label, vec![code.to_lowercase(), name.to_lowercase()])
        })
        .collect()
}
/// Slider fraction → strength level and back.
pub fn level_at(fraction: f32) -> u32 {
    (LEVEL_MIN as f32 + fraction.clamp(0., 1.) * (LEVEL_MAX - LEVEL_MIN) as f32).round() as u32
}
pub fn level_fraction(level: u32) -> f32 {
    (level.clamp(LEVEL_MIN, LEVEL_MAX) - LEVEL_MIN) as f32 / (LEVEL_MAX - LEVEL_MIN) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1e-12)
    }
    fn unit(c: Category, symbol: &str) -> usize {
        c.units().iter().position(|u| u.symbol == symbol).unwrap()
    }
    /// AWL_130 T3: known values, round trips, free text.
    #[test]
    fn t3_units() {
        use Category::*;
        let cases = [
            (Length, 1., "mi", "km", 1.609344),
            (Temperature, 100., "°C", "°F", 212.),
            (Temperature, 0., "°C", "K", 273.15),
            (Weight, 1., "lb", "kg", 0.45359237),
            (Data, 1., "GB", "MB", 1000.),
            (Data, 1., "GiB", "MiB", 1024.),
            (Speed, 60., "mph", "km/h", 96.56064),
            (Volume, 1., "gal", "L", 3.785411784),
            (Area, 1., "ac", "m²", 4046.8564224),
            (Time, 1., "h", "s", 3600.),
            (Temperature, -40., "°F", "°C", -40.),
        ];
        for (c, amount, from, to, want) in cases {
            let got = convert(c, amount, unit(c, from), unit(c, to));
            assert!(close(got, want), "{amount} {from} → {to}: {got} != {want}");
        }
        for c in CATEGORIES {
            let n = c.units().len();
            let (a, b) = c.defaults();
            assert!(a < n && b < n);
            for i in 0..n {
                for j in 0..n {
                    for v in [1., 37.5, -12.25, 1e6] {
                        let back = convert(c, convert(c, v, i, j), j, i);
                        assert!(close(back, v), "{} {i}->{j}->{i}: {back} != {v}", c.name());
                    }
                }
            }
        }
        // Every alias names one unit only.
        let mut seen = std::collections::HashSet::new();
        for c in CATEGORIES {
            for u in c.units() {
                for a in u.aliases {
                    assert!(seen.insert(*a), "alias {a} twice");
                    assert_eq!(*a, a.to_lowercase());
                }
            }
        }
        assert_eq!(
            parse_units("5 km to mi"),
            Typed::Units {
                amount: 5.,
                category: Length,
                from: unit(Length, "km"),
                to: Some(unit(Length, "mi")),
            }
        );
        assert_eq!(
            parse_units("100 f in c"),
            Typed::Units {
                amount: 100.,
                category: Temperature,
                from: unit(Temperature, "°F"),
                to: Some(unit(Temperature, "°C")),
            }
        );
        assert_eq!(
            parse_units("3.5 lb kg"),
            Typed::Units {
                amount: 3.5,
                category: Weight,
                from: unit(Weight, "lb"),
                to: Some(unit(Weight, "kg")),
            }
        );
        assert_eq!(
            parse_units("2 fl oz to ml"),
            Typed::Units {
                amount: 2.,
                category: Volume,
                from: unit(Volume, "fl oz"),
                to: Some(unit(Volume, "mL")),
            }
        );
        assert!(
            matches!(parse_units("5 km to kg"), Typed::Mismatch(m) if m.contains("Can't convert"))
        );
        assert_eq!(parse_units("hello"), Typed::Invalid);
        assert_eq!(parse_units("5 parsecs"), Typed::Invalid);
        assert_eq!(parse_units(""), Typed::Empty);
        assert_eq!(parse_units("1,250.5"), Typed::Amount(1250.5));
        assert_eq!(parse_units("-3"), Typed::Amount(-3.));
        assert_eq!(
            parse_units("12 GB"),
            Typed::Units {
                amount: 12.,
                category: Data,
                from: unit(Data, "GB"),
                to: None,
            }
        );
        assert_eq!(format_amount(3.106855961), "3.10686");
        assert_eq!(format_amount(1234567.), "1,234,567");
        assert_eq!(format_amount(-0.5), "-0.5");
        assert_eq!(format_amount(0.), "0");
    }
    /// AWL_130 T4: currency maths (parsing is in the app crate).
    #[test]
    fn t4_currency_maths() {
        let r = Rates::new(
            "2026-12-07".into(),
            vec![
                ("USD".into(), 1.0865),
                ("GBP".into(), 0.8367),
                ("BAD".into(), f64::NAN),
            ],
        );
        assert_eq!(r.rates.len(), 3);
        let (eur, usd, gbp) = (
            r.index("EUR").unwrap(),
            r.index("USD").unwrap(),
            r.index("GBP").unwrap(),
        );
        assert_eq!(r.rates[eur].1, 1.);
        assert!(close(r.convert(1., usd, gbp).unwrap(), 0.8367 / 1.0865));
        assert!(close(r.convert(100., eur, usd).unwrap(), 108.65));
        assert!(!RATES_URL.contains('?'), "no query string");
        assert!(RATES_URL.starts_with("https://"));
        assert!(RATES_URL.ends_with("/EUR"), "fixed base only");
        assert_eq!(currency_name("NGN"), "Nigerian naira");
        let r = Rates::new("d".into(), vec![("NGN".into(), 1700.), ("USD".into(), 1.1)]);
        let naira = currency_choices(&r)
            .into_iter()
            .position(|(_, keys)| keys.iter().any(|k| k.contains("naira")));
        assert_eq!(naira, r.index("NGN"), "typing naira finds NGN");
        assert!(rates_stale(None, 100));
        assert!(!rates_stale(Some(1000), 1000 + RATES_STALE - 1));
        assert!(rates_stale(Some(1000), 1000 + RATES_STALE));
        assert_eq!(format_money(1234.5), "1,234.50");
        assert_eq!(format_money(0.001234), "0.001234");
        assert_eq!(currency_name("GBP"), "British pound");
    }
    #[test]
    fn t6_estimate_maths_names_and_sizes() {
        assert_eq!(sample_slices(1000), vec![(0, 1000)]);
        assert_eq!(sample_slices(SAMPLE_WHOLE), vec![(0, SAMPLE_WHOLE)]);
        let big = 200 * 1024 * 1024;
        let s = sample_slices(big);
        assert_eq!(s.len(), SAMPLES as usize);
        assert_eq!(s[0].0, 0);
        assert_eq!(s.last().unwrap().0 + SAMPLE_LEN, big);
        assert!(s.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0));
        assert_eq!(estimate(1000, 100, 35, 10), 360);
        assert_eq!(estimate(1000, 0, 0, 10), 10);
        assert!(
            already_compressed("MP4") && already_compressed("jpg") && already_compressed("zip")
        );
        assert!(
            !already_compressed("txt") && !already_compressed("bmp") && !already_compressed("exe")
        );
        assert_eq!(format_size(200 * 1024 * 1024), "200 MB");
        assert_eq!(format_size(70 * 1024 * 1024 + 100 * 1024), "70.1 MB");
        assert_eq!(format_size(512), "512 bytes");
        let taken = |p: &std::path::Path| {
            let n = p.file_name().unwrap().to_string_lossy().to_string();
            n == "a.txt.zip" || n == "a.txt (2).zip"
        };
        let dir = std::path::Path::new("C:\\x");
        assert_eq!(
            unique_path(dir, "a.txt", "zip", taken),
            dir.join("a.txt (3).zip")
        );
        assert_eq!(unique_path(dir, "b", "zip", taken), dir.join("b.zip"));
        for l in LEVEL_MIN..=LEVEL_MAX {
            assert_eq!(level_at(level_fraction(l)), l);
        }
        assert_eq!(level_at(-1.), LEVEL_MIN);
        assert_eq!(level_at(2.), LEVEL_MAX);
    }
    /// AWL_131 A1: type-to-find ranking and the match list's place.
    /// AWL_159: the kinds, and the plans grow smaller with strength,
    /// never upscale, keep even sizes and aim near a requested size.
    #[test]
    fn v2_media_plans() {
        assert_eq!(media_kind("MP4"), MediaKind::Video);
        assert_eq!(media_kind("mov"), MediaKind::Video);
        assert_eq!(media_kind("JPG"), MediaKind::Image);
        assert_eq!(media_kind("png"), MediaKind::Image);
        assert_eq!(media_kind("gif"), MediaKind::Other, "animation would be lost");
        assert_eq!(media_kind("txt"), MediaKind::Other);
        // A 25 MB, 60 s 1080p clip: about 3.2 Mbit/s of picture.
        let source = source_video_bps(25 * 1024 * 1024, 600_000_000, 128_000.);
        assert!((source - 3_367_000.).abs() < 10_000., "{source}");
        let mut last = u32::MAX;
        for level in LEVEL_MIN..=LEVEL_MAX {
            let p = video_plan(level, 1920, 1080, source);
            assert!(p.video_bps < last, "level {level} lower bitrate");
            last = p.video_bps;
            assert!(p.width <= 1920 && p.height <= 1080 && p.width % 2 == 0 && p.height % 2 == 0);
            assert!((p.width as f64 / p.height as f64 - 16. / 9.).abs() < 0.01);
            let est = video_estimate(p, 600_000_000, true);
            assert!(est < 25 * 1024 * 1024, "level {level} {est}");
        }
        let six = video_plan(6, 1920, 1080, source);
        assert_eq!((six.width, six.height), (1920, 1080));
        assert!(video_estimate(six, 600_000_000, true) < 25 * 1024 * 1024 / 2, "default halves it");
        let nine = video_plan(9, 1920, 1080, source);
        assert_eq!((nine.width, nine.height), (854, 480));
        // Portrait: the shorter side is limited; small videos never grow.
        let tall = video_plan(8, 1080, 1920, source);
        assert_eq!((tall.width, tall.height), (720, 1280));
        assert_eq!(video_plan(9, 320, 240, 400_000.).width, 320);
        assert_eq!(video_plan(9, 320, 240, 100.).video_bps, VIDEO_MIN_BPS);
        // To a size: 10 MB over 60 s.
        let fit = video_plan_for_size(1920, 1080, 10 * 1024 * 1024, 600_000_000, true);
        let got = video_estimate(fit, 600_000_000, true);
        assert!(got.abs_diff(10 * 1024 * 1024) < 200_000, "{got}");
        let tiny = video_plan_for_size(1920, 1080, 2 * 1024 * 1024, 600_000_000, true);
        assert!(tiny.height < 1080 && tiny.height >= 240, "thin bitrate shrinks the picture");
        // Pictures: quality falls with strength; big ones shrink from 6.
        assert_eq!(image_plan(1), (0.92, None));
        assert!(image_plan(9).0 < image_plan(6).0 && image_plan(6).0 < image_plan(1).0);
        assert_eq!(image_plan(5).1, None);
        assert_eq!(image_plan(9).1, Some(1920));
    }
    #[test]
    fn a1_rank_options_and_match_rects() {
        let weights = unit_choices(Category::Weight);
        let r = rank_options("pou", &weights);
        assert_eq!(weights[r[0]].0, "Pounds (lb)");
        assert_eq!(rank_options("", &weights).len(), weights.len());
        assert!(rank_options("zzz", &weights).is_empty());
        let rates = Rates::new(
            "d".into(),
            vec![
                ("USD".into(), 1.),
                ("GBP".into(), 0.8),
                ("JPY".into(), 170.),
            ],
        );
        let cur = currency_choices(&rates);
        for q in ["gbp", "pound", "Brit"] {
            assert!(cur[rank_options(q, &cur)[0]].0.starts_with("GBP"), "{q}");
        }
        let f = format_choices();
        assert_eq!(f[rank_options("jp", &f)[0]].0, "JPEG");
        assert_eq!(f[rank_options("tiff", &f)[0]].0, "TIFF");
        let c = category_choices();
        assert_eq!(c[rank_options("temp", &c)[0]].0, "Temperature");
        // A word inside a name ranks after a name that starts with it.
        let lengths = unit_choices(Category::Length);
        let m = rank_options("mi", &lengths);
        assert_eq!(lengths[m[0]].0, "Miles (mi)");
        for scale in [1., 1.25, 1.5, 2.] {
            let d = [10. * scale, 100. * scale, 400. * scale, 164. * scale];
            let rects = match_rects(d, 5, scale);
            assert_eq!(rects.len(), MATCHES);
            for (k, r) in rects.iter().enumerate() {
                assert!(r[0] >= d[0] && r[2] <= d[2] && r[1] >= d[1] && r[3] <= d[3]);
                assert!(r[3] > r[1]);
                if k > 0 {
                    assert!(r[1] >= rects[k - 1][3]);
                }
            }
        }
    }
    /// AWL_130 T2 (the part in this module): targets don't overlap and hit
    /// themselves; the whole view stays between top and bottom.
    #[test]
    fn t2_targets_hit_themselves() {
        for kind in [ToolKind::Compressor, ToolKind::Converter] {
            for tab in TABS {
                let tool = Tool { kind, tab };
                for scale in [1., 1.25, 1.5, 2.] {
                    for (top, bottom) in [(20., 400.), (60., 320.)] {
                        let v = ToolView::layout(tool, 100., 700., top, bottom, scale);
                        let t = v.targets();
                        for (n, (hit, r)) in t.iter().enumerate() {
                            assert!(r[0] < r[2] && r[1] < r[3], "{hit:?} empty");
                            assert!(r[1] >= top * scale - 0.01 && r[3] <= bottom * scale + 0.01);
                            let c = [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.];
                            let got = v.hit(c[0], c[1]);
                            match hit {
                                ToolHit::Track(row, _) => {
                                    assert!(
                                        matches!(got, Some(ToolHit::Track(r2, _)) if r2 == *row)
                                    )
                                }
                                _ => assert_eq!(got, Some(*hit)),
                            }
                            for (other, o) in t.iter().skip(n + 1) {
                                let overlap =
                                    r[0] < o[2] && o[0] < r[2] && r[1] < o[3] && o[1] < r[3];
                                assert!(!overlap, "{hit:?} overlaps {other:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
