use clap::{Parser, Subcommand};
use pollard_rho::{
    algorithms::factorize,
    util::{self},
};

#[derive(Parser)]
#[command(name = "factorize")]
#[command(
    about = "Integer factorization and primality testing toolkit",
    long_about = ""
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Factorize integers using Brent's improvement of Pollard's rho algorithm.
    ///
    ///Expected runtime O(n^(1/4)). Well-suited for large semi-primes and
    ///numbers with mid-sized factors. Returns the full prime factorization.
    Pollard {
        /// One or more integers to factorize (arbitrarily large)
        #[arg(required = true, value_name = "NUMBER")]
        numbers: Vec<String>,

        /// Print elapsed time for each factorization
        #[arg(short, long)]
        timing: bool,

        /// Re-multiply all factors and confirm they equal the input
        #[arg(short, long)]
        verify: bool,

        /// Miller-Rabin rounds used for primality checks during recursion.
        /// Higher = more accurate, slower. Default: 20.
        #[arg(short, long, default_value_t = 20, value_name = "N")]
        rounds: u32,
    },

    /// Test whether integers are prime using Miller-Rabin probabilistic primality testing.
    ///
    /// With the default 20 rounds the false-positive rate is at most 4^(-20) ≈ 10^(-12).
    #[command(name = "is-prime")]
    IsPrime {
        /// One or more integers to test (arbitrarily large)
        #[arg(required = true, value_name = "NUMBER")]
        numbers: Vec<String>,

        /// Number of Miller-Rabin rounds. Higher = more accurate, slower. Default: 20.
        #[arg(short, long, default_value_t = 20, value_name = "N")]
        rounds: u32,

        /// Print detailed reasoning alongside with the verdict
        #[arg(short, long)]
        verbose: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Pollard {
            numbers,
            timing,
            verify,
            rounds,
        } => factorize::pollard_rho_brent(&numbers, timing, verify, rounds),
        Commands::IsPrime {
            numbers,
            rounds,
            verbose,
        } => util::is_prime(&numbers, rounds, verbose),
    }
}
