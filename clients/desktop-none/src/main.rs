use bellwake_desktop_core::{run, ui::Ui};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(Ui::None, &[])
}
