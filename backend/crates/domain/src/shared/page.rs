//! Paging for lists.

use serde::Serialize;
use utoipa::ToSchema;

/// Largest page a caller can ask for, so one request cannot load a whole table.
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_PAGE_SIZE: u32 = 20;

/// Which slice of a list to load. Always holds usable values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    /// Page number, starting at 1.
    pub page: u32,
    /// Rows per page.
    pub page_size: u32,
}

impl PageRequest {
    /// Builds a request from optional input, pulling odd values into range.
    pub fn new(page: Option<u32>, page_size: Option<u32>) -> Self {
        Self {
            page: page.unwrap_or(1).max(1),
            page_size: page_size
                .unwrap_or(DEFAULT_PAGE_SIZE)
                .clamp(1, MAX_PAGE_SIZE),
        }
    }

    /// Number of rows to skip.
    pub fn offset(self) -> i64 {
        i64::from(self.page - 1) * i64::from(self.page_size)
    }

    /// Number of rows to load.
    pub fn limit(self) -> i64 {
        i64::from(self.page_size)
    }
}

/// One page of a list.
#[derive(Debug, Serialize, ToSchema)]
pub struct Page<T> {
    /// Rows on this page.
    pub items: Vec<T>,
    /// Rows across all pages.
    pub total: i64,
    /// This page's number, starting at 1.
    pub page: u32,
    /// Rows per page.
    pub page_size: u32,
}

impl<T> Page<T> {
    /// Combines loaded rows with the request they answer.
    pub fn new(items: Vec<T>, total: i64, request: PageRequest) -> Self {
        Self {
            items,
            total,
            page: request.page,
            page_size: request.page_size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulls_odd_values_into_range() {
        let request = PageRequest::new(Some(0), Some(5_000));
        assert_eq!((request.page, request.page_size), (1, MAX_PAGE_SIZE));
        assert_eq!(request.offset(), 0);
    }

    #[test]
    fn offset_skips_earlier_pages() {
        assert_eq!(PageRequest::new(Some(3), Some(20)).offset(), 40);
    }
}
