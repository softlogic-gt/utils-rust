use std::{error::Error, fmt, str::FromStr};

const UNITS: [&str; 30] = [
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];
const TENS: [&str; 7] = [
    "treinta",
    "cuarenta",
    "cincuenta",
    "sesenta",
    "setenta",
    "ochenta",
    "noventa",
];
const HUNDREDS: [&str; 9] = [
    "ciento",
    "doscientos",
    "trescientos",
    "cuatrocientos",
    "quinientos",
    "seiscientos",
    "setecientos",
    "ochocientos",
    "novecientos",
];
const MILLION: u64 = 1_000_000;
const BILLION: u64 = 1_000_000_000_000;
/// ICU stops spelling at a trillion (10^18) and prints digits instead.
const LIMIT: u64 = 1_000_000_000_000_000_000;

/// A currency PHP's `numberSpellout` knows. The word follows the amount: `un QUETZAL`, `dos QUETZALES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    /// `Q`
    Q,
    /// `GTQ`
    Gtq,
    /// `US$`
    UsDollar,
}

impl Currency {
    fn word(self, singular: bool) -> &'static str {
        match (self, singular) {
            (Self::Q | Self::Gtq, true) => "QUETZAL",
            (Self::Q | Self::Gtq, false) => "QUETZALES",
            (Self::UsDollar, true) => "DÓLAR",
            (Self::UsDollar, false) => "DÓLARES",
        }
    }
}

/// The code is not one of `Q`, `GTQ` or `US$`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownCurrency(pub String);

impl fmt::Display for UnknownCurrency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown currency {:?}; expected Q, GTQ or US$", self.0)
    }
}

impl Error for UnknownCurrency {}

impl FromStr for Currency {
    type Err = UnknownCurrency;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        match code {
            "Q" => Ok(Self::Q),
            "GTQ" => Ok(Self::Gtq),
            "US$" => Ok(Self::UsDollar),
            _ => Err(UnknownCurrency(code.to_string())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellOutError {
    /// The amount is not `[-]digits[separator digits]` (ADR 0002).
    InvalidAmount,
    /// A part of the amount has more than 18 digits.
    TooLarge,
}

impl fmt::Display for SpellOutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAmount => f.write_str("the amount is not a decimal number"),
            Self::TooLarge => f.write_str("a part of the amount has more than 18 digits"),
        }
    }
}

impl Error for SpellOutError {}

/// The optional arguments of PHP's `numberSpellout`, with the same defaults.
#[derive(Debug, Clone)]
pub struct SpellOutOptions<'a> {
    /// Appended after the integer part. PHP: `$aCurrency`, default none.
    pub currency: Option<Currency>,
    /// Width the decimal part is right-padded to; `0` drops the decimals. PHP: `$aDecimals`, default 2.
    pub decimals: usize,
    /// Splits the amount into integer and decimal part. PHP: `$aDecimalSeparator`, default `.`.
    pub separator: &'a str,
    /// Written between both parts. PHP: `$aDecimalSeparatorWord`, default `con`.
    pub separator_word: &'a str,
}

impl Default for SpellOutOptions<'_> {
    fn default() -> Self {
        Self {
            currency: None,
            decimals: 2,
            separator: ".",
            separator_word: "con",
        }
    }
}

/// Spells an amount out in Spanish, e.g. `150.75` with `Currency::Q` is
/// `ciento cincuenta QUETZALES con setenta y cinco`.
pub fn spell_out(amount: &str, options: &SpellOutOptions) -> Result<String, SpellOutError> {
    if options.separator.is_empty() {
        return Err(SpellOutError::InvalidAmount);
    }
    let mut parts = amount.split(options.separator);
    let integer_part = parts.next().unwrap_or_default();
    let decimal_part = parts.next();

    let (negative, digits) = integer_part
        .strip_prefix('-')
        .map_or((false, integer_part), |rest| (true, rest));
    let integer = parse_digits(digits)?;

    let mut output = spell(integer, false);
    if negative && integer != 0 {
        output.insert_str(0, "menos ");
    } else if output == "uno" {
        output = "un".to_string();
    }

    if let Some(currency) = options.currency {
        output.push(' ');
        output.push_str(currency.word(!negative && integer == 1));
    }

    if let Some(decimals) = decimal_part.filter(|_| options.decimals > 0) {
        let padded = format!("{decimals:0<width$}", width = options.decimals);
        let leading_zeros = decimals.bytes().take_while(|&digit| digit == b'0').count();

        output.push(' ');
        output.push_str(options.separator_word);
        output.push(' ');
        output.push_str(&"cero ".repeat(leading_zeros));
        output.push_str(&spell(parse_digits(&padded)?, false));
    }

    Ok(output)
}

fn parse_digits(digits: &str) -> Result<u64, SpellOutError> {
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return Err(SpellOutError::InvalidAmount);
    }
    if digits.trim_start_matches('0').len() > 18 {
        return Err(SpellOutError::TooLarge);
    }

    Ok(digits
        .bytes()
        .fold(0, |value, digit| value * 10 + u64::from(digit - b'0')))
}

/// `counted` is true for a number that multiplies a scale word, which takes `un` (ICU also hides a soft hyphen in
/// its hundreds there; ADR 0006 drops it).
fn spell(number: u64, counted: bool) -> String {
    debug_assert!(number < LIMIT);
    if number == 0 {
        return UNITS[0].to_string();
    }

    let mut words = Vec::new();
    let (billions, rest) = (number / BILLION, number % BILLION);
    scaled(&mut words, billions, "billón", "billones");
    scaled(&mut words, rest / MILLION, "millón", "millones");
    below_million(&mut words, rest % MILLION, counted);

    words.join(" ")
}

fn scaled(words: &mut Vec<String>, count: u64, singular: &str, plural: &str) {
    match count {
        0 => {}
        1 => words.push(format!("un {singular}")),
        _ => {
            below_million(words, count, true);
            words.push(plural.to_string());
        }
    }
}

fn below_million(words: &mut Vec<String>, number: u64, counted: bool) {
    let (thousands, rest) = (number / 1000, number % 1000);

    match thousands {
        0 => {}
        1 => words.push("mil".to_string()),
        _ => {
            below_thousand(words, thousands, true);
            words.push("mil".to_string());
        }
    }
    if rest > 0 {
        below_thousand(words, rest, counted);
    }
}

fn below_thousand(words: &mut Vec<String>, number: u64, counted: bool) {
    let (hundreds, rest) = (number / 100, number % 100);

    if hundreds == 1 && rest == 0 {
        words.push("cien".to_string());
        return;
    }
    if hundreds > 0 {
        words.push(HUNDREDS[hundreds as usize - 1].to_string());
    }
    if rest == 0 {
        return;
    }

    let word = match rest {
        0..=29 => UNITS[rest as usize].to_string(),
        _ if rest % 10 == 0 => TENS[rest as usize / 10 - 3].to_string(),
        _ => format!("{} y {}", TENS[rest as usize / 10 - 3], UNITS[rest as usize % 10]),
    };
    words.push(if counted { apocopate(word) } else { word });
}

/// `uno` becomes `un` and `veintiuno` becomes `veintiún` when a scale word follows.
fn apocopate(word: String) -> String {
    if let Some(stem) = word.strip_suffix("veintiuno") {
        format!("{stem}veintiún")
    } else if let Some(stem) = word.strip_suffix("uno") {
        format!("{stem}un")
    } else {
        word
    }
}
