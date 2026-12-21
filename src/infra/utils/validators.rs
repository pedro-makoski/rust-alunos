use chrono::{Local, NaiveDate};
use validator::ValidationError;

pub fn validate_past_or_present(date: &NaiveDate) -> Result<(), ValidationError> {
    let today = Local::now().date_naive();
    if *date > today {
        let mut err = ValidationError::new("past_or_present");
        err.message = Some("Você não pode ter nascido no futuro".into());
        return Err(err);
    }
    Ok(())
}

pub fn validate_past(date: &NaiveDate) -> Result<(), ValidationError> {
    let today = Local::now().date_naive();
    if *date >= today {
        let mut err = ValidationError::new("past");
        err.message = Some("A data deve estar no passado".into());
        return Err(err);
    }
    Ok(())
}
