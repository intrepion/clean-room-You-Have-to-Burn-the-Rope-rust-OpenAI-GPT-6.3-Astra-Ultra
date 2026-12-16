use bellwake_desktop_iced::ADAPTER;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    bellwake_desktop_core::run(ADAPTER.ui, &[ADAPTER])
}
