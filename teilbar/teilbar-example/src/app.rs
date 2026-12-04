use std::sync::Arc;

use teilbar_ext::{ExtensionError, Task};

use crate::contract::{App, Content, Header, Sidebar, Status};
use crate::style::DemoStyle;

/// The root shell. It knows point ids and contracts, not concrete types.
pub struct DemoApp {
    header: Arc<dyn Header>,
    sidebar: Arc<dyn Sidebar>,
    content: Arc<dyn Content>,
    statuses: Vec<Arc<dyn Status>>,
}

impl DemoApp {
    pub fn new(
        header: Arc<dyn Header>,
        sidebar: Arc<dyn Sidebar>,
        content: Arc<dyn Content>,
        statuses: Vec<Arc<dyn Status>>,
    ) -> Self {
        Self {
            header,
            sidebar,
            content,
            statuses,
        }
    }
}

impl App for DemoApp {
    fn draw(
        &self,
        mut ui: teilbar_ext::UiBuilder,
    ) -> Task<Result<teilbar_ext::UiBuilder, ExtensionError>> {
        let header = Arc::clone(&self.header);
        let sidebar = Arc::clone(&self.sidebar);
        let content = Arc::clone(&self.content);
        let statuses = self.statuses.clone();
        Task::new(async move {
            let style = DemoStyle::default();
            let mut column = ui.styled_column(style.root);
            column.set_min_size(ui.max_rect().size());

            let child = column.child();
            let child = header.draw(child).await?;
            column.add(child);

            let mut row = column.row(0.0, teilbar_ui::Padding::ZERO);

            let child = row.child();
            let child = sidebar.draw(child).await?;
            row.add(child);

            let child = row.child();
            let child = content.draw(child).await?;
            row.add(child);

            column.add(row);

            let status_style = style
                .status
                .with_min_size(egui::vec2(column.max_rect().width(), 0.0));
            let mut footer = column.styled_row(status_style);
            for status in &statuses {
                let text = status.text().await?;
                footer.label_with_style(text, style.muted.clone());
            }
            column.add(footer);

            ui.add(column);
            Ok(ui)
        })
    }
}
