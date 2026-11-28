use crate::domain::listing::Listing;

impl Listing {
    pub fn extend_to(&mut self, index: usize) {
        if index >= self.len() {
            return;
        }
        let start = self.anchor_index().unwrap_or(self.cursor);
        let anchor = self.anchor.take().or_else(|| self.selected_name());
        let (low, high) = (start.min(index), start.max(index));
        self.marked = (low..=high)
            .filter_map(|position| self.get(position))
            .map(|entry| entry.name.clone())
            .collect();
        self.cursor = index;
        self.anchor = anchor;
    }

    fn anchor_index(&self) -> Option<usize> {
        let name = self.anchor.as_ref()?;
        self.visible().position(|entry| &entry.name == name)
    }
}
