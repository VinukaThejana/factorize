use ::factorize::util;
use clap::{Parser, Subcommand};
use factorize::algorithms::factorize;

#[derive(Parser)]
#[command(name = "factorize")]
#[command(author, version)]
#[command(propagate_version = true)]
#[command(about = "Integer factorization and primality testing toolkit")]
#[command(long_about = concat!(
    "Factorizes arbitrarily large integers into their prime components\n",
    "and tests integers for primality.\n",
    "\n",
    "EXAMPLES:\n",
    "  factorize pollard 35 100160063 --timing --verify\n",
    "  factorize is-prime 97 7919 --verbose",
))]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Factorize integers using Brent's improvement of Pollard's rho algorithm.
    #[command(about = "Factorize integers using Pollard-Brent rho [O(n^1/4)]")]
    #[command(long_about = concat!(
        "Factorizes each input into its full prime factorization.\n",
        "\n",
        "Uses Brent's improvement of Pollard's rho algorithm. A factor is\n",
        "found, then both the factor and cofactor are recursively decomposed\n",
        "until all parts are prime. Performance degrades for numbers whose\n",
        "smallest prime factor exceeds ~50 digits.\n",
        "\n",
        "EXAMPLES:\n",
        "  factorize pollard 35\n",
        "  factorize pollard 600851475143 --timing\n",
        "  factorize pollard 35 100160063 --timing --verify --rounds 40",
    ))]
    Pollard {
        /// One or more integers to factorize (decimal, any size)
        #[arg(required = true, value_name = "NUMBER")]
        numbers: Vec<String>,

        /// Print how long each factorization took
        #[arg(short, long)]
        timing: bool,

        /// Verify result by multiplying factors back together
        #[arg(short, long)]
        verify: bool,

        /// Miller-Rabin rounds for internal primality checks [default: 20]
        #[arg(short, long, default_value_t = 20, value_name = "N")]
        rounds: u32,
    },

    /// Test whether integers are prime using Miller-Rabin primality testing.
    #[command(name = "is-prime")]
    #[command(long_about = concat!(
        "Tests each input for primality using the Miller-Rabin algorithm.\n",
        "\n",
        "A composite verdict is always certain. A prime verdict is correct\n",
        "with probability ≥ 1 - 4^(-N), where N is the number of rounds.\n",
        "The default of 20 rounds gives a false-positive rate of ≤ 10^-12.\n",
        "\n",
        "EXAMPLES:\n",
        "  factorize is-prime 97\n",
        "  factorize is-prime 97 100 7919 --verbose\n",
        "  factorize is-prime 10007 --rounds 40 --verbose",
    ))]
    IsPrime {
        /// One or more integers to test (decimal, any size)
        #[arg(required = true, value_name = "NUMBER")]
        numbers: Vec<String>,

        /// Miller-Rabin rounds — higher is more accurate [default: 20]
        #[arg(short, long, default_value_t = 20, value_name = "N")]
        rounds: u32,

        /// Print reasoning alongside each verdict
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
