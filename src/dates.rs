/// What PHP's `fechaHumanoAMysql` returns when the input cannot be parsed.
pub const HUMAN_TO_MYSQL_FAILURE: &str = "0000-00-00 00:00";
/// What PHP's `fechaMysqlAHumano` returns when the input cannot be parsed.
pub const MYSQL_TO_HUMAN_FAILURE: &str = "00-00-0000 00:00";

/// Converts `d/m/Y` or `d/m/Y H:i` to `Y-m-d` or `Y-m-d H:i`.
///
/// `separator` goes between day, month and year. A date or time that does not exist (31/02/2023, month 13, 24:00)
/// is `None`, where PHP's Carbon rolls it over (31/02/2023 becomes 2023-03-03), as is text that does not match;
/// PHP returns [`HUMAN_TO_MYSQL_FAILURE`] for the latter.
pub fn human_to_mysql_date(date: &str, separator: &str) -> Option<String> {
    let (text, with_time) = split_time(date);
    let mut input = Input(text);

    let day = input.number(1, 2)?;
    input.literal(separator)?;
    let month = input.number(1, 2)?;
    input.literal(separator)?;
    let year = input.number(1, 4)?;
    let time = input.time(with_time)?;

    let moment = Moment::new(year, month, day, time)?;
    Some(moment.write(|year, month, day| format!("{year}-{month:02}-{day:02}"), with_time))
}

/// Converts `Y-m-d` or `Y-m-d H:i` to `d/m/Y` or `d/m/Y H:i`; the mirror of [`human_to_mysql_date`].
///
/// `separator` goes between day, month and year of the output. Text that does not match is `None`, where PHP
/// returns [`MYSQL_TO_HUMAN_FAILURE`].
pub fn mysql_to_human_date(date: &str, separator: &str) -> Option<String> {
    let (text, with_time) = split_time(date);
    let mut input = Input(text);

    let year = input.number(1, 4)?;
    input.literal("-")?;
    let month = input.number(1, 2)?;
    input.literal("-")?;
    let day = input.number(1, 2)?;
    let time = input.time(with_time)?;

    let moment = Moment::new(year, month, day, time)?;
    Some(moment.write(
        |year, month, day| format!("{day:02}{separator}{month:02}{separator}{year}"),
        with_time,
    ))
}

/// PHP treats the text as date and time when exactly one space splits it, and keeps its first 16 bytes.
fn split_time(date: &str) -> (&str, bool) {
    if date.split(' ').count() == 2 {
        (date.get(..16).unwrap_or(date), true)
    } else {
        (date, false)
    }
}

/// The unread rest of the text.
struct Input<'a>(&'a str);

impl Input<'_> {
    /// Reads between `min` and `max` ASCII digits, as many as there are.
    fn number(&mut self, min: usize, max: usize) -> Option<i64> {
        let length = self.0.bytes().take(max).take_while(u8::is_ascii_digit).count();
        if length < min {
            return None;
        }
        let (digits, rest) = self.0.split_at(length);
        self.0 = rest;

        digits.parse().ok()
    }

    fn literal(&mut self, text: &str) -> Option<()> {
        self.0 = self.0.strip_prefix(text)?;
        Some(())
    }

    /// Reads ` H:i` (minutes need two digits) when `with_time`, then requires the text to end.
    fn time(&mut self, with_time: bool) -> Option<(i64, i64)> {
        let time = if with_time {
            self.literal(" ")?;
            let hour = self.number(1, 2)?;
            self.literal(":")?;
            (hour, self.number(2, 2)?)
        } else {
            (0, 0)
        };

        self.0.is_empty().then_some(time)
    }
}

/// A date and time that exists.
struct Moment {
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
}

impl Moment {
    /// `None` for a month, day, hour or minute out of range (Carbon would roll it over).
    fn new(year: i64, month: i64, day: i64, (hour, minute): (i64, i64)) -> Option<Self> {
        let exists =
            (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day) && hour < 24 && minute < 60;

        exists.then_some(Self {
            year,
            month,
            day,
            hour,
            minute,
        })
    }

    /// `date` receives the year as PHP's `Y` writes it: four digits.
    fn write(&self, date: impl Fn(&str, i64, i64) -> String, with_time: bool) -> String {
        let mut text = date(&format!("{:04}", self.year), self.month, self.day);

        if with_time {
            text.push_str(&format!(" {:02}:{:02}", self.hour, self.minute));
        }
        text
    }
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
