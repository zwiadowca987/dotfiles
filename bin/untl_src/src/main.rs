use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about = "Prosty menedżer operacji na plikach")]
struct Cli {
    /// Tryb gadatliwy (działa dla każdej subkomendy)
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Kopiuj plik
    Copy {
        /// Co
        source: String,

        /// Gdzie
        destination: String,

        // /// Priorytet 1-5
        // #[arg(short, long, default_value_t = 3)]
        // priorytet: u8,
    },

    /// Pokaż listę zadań
    Move {
        /// Pokaż też ukończone
        #[arg(short, long)]
        all: bool,
    },

    /// Usuń zadanie po numerze
    Remove {
        id: u32,
    },

    Tree {
        id: u32,
    },
}

fn main() {
    let cli = Cli::parse();

    if cli.verbose {
        println!("Tryb gadatliwy włączony");
    }

    match cli.command {
        Commands::Copy { source, destination } => {
            println!("Kopiowanie {} do {}", source, destination);
        }
        Commands::Move { all } => {
            if all {
                println!("Wszystkie zadania");
            } else {
                println!("Tylko nieukończone");
            }
        }
        Commands::Remove { id } => {
            println!("Usuwam zadanie nr {}", id);
        }
    }
}
