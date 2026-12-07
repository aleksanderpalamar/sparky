use crate::domain::listing::Listing;

impl Listing {
    pub fn extend_to(&mut self, index: usize) {
        if index >= self.len() {
            return;
        }
        let start = self.anchor_index().or(self.cursor).unwrap_or(index);
        let anchor = self.anchor.take().or_else(|| self.selected_name());
        let (low, high) = (start.min(index), start.max(index));
        self.marked = (low..=high)
            .filter_map(|position| self.get(position))
            .map(|entry| entry.name.clone())
            .collect();
        self.cursor = Some(index);
        self.anchor = anchor;
    }

    pub(super) fn restore(&mut self, selected: Option<String>) {
        if let Some(index) =
            selected.and_then(|name| self.visible().position(|entry| entry.name == name))
        {
            self.cursor = Some(index);
        }
        if self.anchor_index().is_none() {
            self.anchor = None;
        }
    }

    fn anchor_index(&self) -> Option<usize> {
        let name = self.anchor.as_ref()?;
        self.visible().position(|entry| &entry.name == name)
    }
}
