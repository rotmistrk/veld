use crate::table_items::TableItems;

/// In-memory table with Vec<Vec<String>> storage.
pub struct SimpleTable {
    rows: Vec<Vec<String>>,
    col_count: usize,
}

impl SimpleTable {
    pub fn new(col_count: usize) -> Self {
        Self {
            rows: Vec::new(),
            col_count,
        }
    }

    pub fn with_rows(rows: Vec<Vec<String>>, col_count: usize) -> Self {
        Self { rows, col_count }
    }

    pub fn push_row(&mut self, row: Vec<String>) {
        self.rows.push(row);
    }
}

impl TableItems for SimpleTable {
    fn row_count(&self) -> usize {
        self.rows.len()
    }

    fn column_count(&self) -> usize {
        self.col_count
    }

    fn cell(&self, row: usize, col: usize) -> &str {
        self.rows
            .get(row)
            .and_then(|r| r.get(col))
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    fn set_cell(&mut self, row: usize, col: usize, value: String) -> bool {
        if let Some(r) = self.rows.get_mut(row) {
            while r.len() <= col {
                r.push(String::new());
            }
            r[col] = value;
            true
        } else {
            false
        }
    }
}
