pub struct DateListener {
    current_date: chrono::NaiveDate,
    previous_date: chrono::NaiveDate,
}

impl Default for DateListener {
    fn default() -> Self {
        Self {
            current_date: chrono::Local::now().date_naive(),
            previous_date: chrono::Local::now().date_naive(),
        }
    }
}

impl DateListener {
    pub fn get_date(&self) -> chrono::NaiveDate {
        self.current_date
    }

    pub fn get_mut_date(&mut self) -> &mut chrono::NaiveDate {
        &mut self.current_date
    }

    pub fn set_date(&mut self, date: chrono::NaiveDate) {
        self.previous_date = self.current_date;
        self.current_date = date;
    }

    pub fn has_changed(&self) -> bool {
        self.current_date != self.previous_date
    }

    pub fn changes_used(&mut self) {
        self.previous_date = self.current_date;
    }

    pub fn is_today(&self) -> bool {
        self.current_date == chrono::Local::now().date_naive()
    }
}
