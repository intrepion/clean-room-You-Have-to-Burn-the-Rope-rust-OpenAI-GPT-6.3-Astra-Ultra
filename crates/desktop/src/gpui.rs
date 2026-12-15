// Keep the original launch command as a shortcut to the shared wgpu client.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    bellwake_desktop::run(bellwake_desktop::ui::Ui::Gpui)
}
