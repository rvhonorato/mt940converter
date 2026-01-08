use chrono::NaiveDate;
use core::fmt;
use rust_decimal::Decimal;

#[derive(Debug)]
pub struct YNABTransaction {
    pub date: NaiveDate,
    pub payee: String,
    pub memo: String,
    pub amount: Decimal,
}

impl YNABTransaction {
    pub fn new() -> Self {
        YNABTransaction {
            date: NaiveDate::MIN,
            payee: String::new(),
            memo: String::new(),
            amount: Decimal::ZERO,
        }
    }
}

impl fmt::Display for YNABTransaction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let amount_str = if self.amount >= Decimal::ZERO {
            format!("+{}", self.amount)
        } else {
            // Negative sign is already included in the decimal
            format!("{}", self.amount)
        };

        write!(
            f,
            "{},{},{},{}",
            self.date.format("%d/%m/%Y"),
            self.payee,
            self.memo,
            amount_str
        )
    }
}
