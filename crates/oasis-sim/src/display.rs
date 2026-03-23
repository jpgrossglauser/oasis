//! Terminal display for the simulation engine.

use colored::Colorize;

pub struct Display {
    scenario_name: String,
}

impl Display {
    pub fn new(name: &str) -> Self {
        Self { scenario_name: name.to_owned() }
    }

    pub fn header(&self) {
        println!();
        println!("{}", "╔════════════════════════════════════════════════╗".bright_blue());
        println!(
            "{}  {:<46}{}",
            "║".bright_blue(),
            format!("OASIS  —  {}", self.scenario_name).bold(),
            "║".bright_blue()
        );
        println!(
            "{}  {:<46}{}",
            "║".bright_blue(),
            "DEMP-SPEC v0.6.0",
            "║".bright_blue()
        );
        println!("{}", "╚════════════════════════════════════════════════╝".bright_blue());
        println!();
    }

    pub fn section(&self, title: &str) {
        println!("\n{}", format!("── {title}").bold().cyan());
    }

    pub fn step(&self, msg: &str) {
        println!("  {} {}", "·".cyan(), msg);
    }

    pub fn ok(&self, msg: &str) {
        println!("  {} {}", "✓".green().bold(), msg);
    }

    pub fn warn(&self, msg: &str) {
        println!("  {} {}", "!".yellow().bold(), msg);
    }

    pub fn event(&self, n: usize, total: usize, id: &str, type_label: &'static str) {
        let _label_str = type_label;
        let coloured = match type_label {
            "alert.zone" | "alert.system" | "alert.federated" | "alert.open" => {
                type_label.red().bold().to_string()
            }
            "cdm.poll" | "cdm.vote" | "cdm.result" => type_label.yellow().bold().to_string(),
            "membership.join" | "membership.leave" => type_label.magenta().bold().to_string(),
            "annotation" => type_label.bright_black().bold().to_string(),
            _ => type_label.white().bold().to_string(),
        };
        println!(
            "  [{:>3}/{:<3}] {} {}",
            n,
            total,
            coloured,
            id.bright_black()
        );
    }

    pub fn done(&self) {
        println!();
        println!(
            "  {} Simulation '{}' complete.",
            "✓".green().bold(),
            self.scenario_name.bold()
        );
        println!();
    }

    /// Static helpers — usable without a Display instance (e.g. from engine helper fns).
    pub fn annotation(text: &str) {
        println!("  {} {}", "📝", text.italic());
    }

    pub fn ok_static(msg: &str) {
        println!("  {} {}", "✓".green().bold(), msg);
    }
}
