fn main() -> Result<(), Box<dyn std::error::Error>> {
    bellwake_desktop::run(bellwake_desktop::ui::Ui::default())
}
