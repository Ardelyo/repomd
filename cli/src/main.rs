use clap::{Args, Parser, Subcommand, ValueEnum};
use console::{style, StyledObject, Term};
use dialoguer::{theme::ColorfulTheme, Input, Select};
use indicatif::{ProgressBar, ProgressStyle};
use repomd_core::{generate_with_stats, Config, GenerationStats, OmitReason, Preset, DEFAULT_TOKENS, MIN_TOKENS};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::time::Duration;

const EXAMPLES: &str = "\
Examples:
  repomd                              Ask a few questions, then write repo.md
  repomd .                            This folder, best detail that fits 50k tokens
  repomd owner/repo                   A GitHub repository, no clone needed
  repomd . --focus \"login session\"    Full code for what matches, signatures for the rest
  repomd . -p ultra --copy            Smallest form, straight to the clipboard
  repomd . -t 128k -o - | less        Print to the terminal instead of a file
  repomd inspect .                    See how files are ranked before generating";

#[derive(Parser)]
#[command(
    name = "repomd",
    version,
    about = "Turn a repository into one Markdown file that an AI model can read.",
    after_help = EXAMPLES,
    args_conflicts_with_subcommands = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[command(flatten)]
    generate: GenerateArgs,
}

#[derive(Subcommand)]
enum Commands {
    /// Write the context file (same as `repomd <SOURCE>`)
    Generate(GenerateArgs),
    /// Show how files are ranked and what would be left out, without writing anything
    Inspect(InspectArgs),
    /// Explain the presets and show the defaults
    Config,
    /// Show how to update repomd
    Update,
}

#[derive(Args)]
struct GenerateArgs {
    /// Folder, Git URL, or GitHub name such as owner/repo
    #[arg(default_value = ".")]
    source: String,

    /// Output file, or - for standard output [default: repo.md, or nothing with --copy]
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Token limit for the whole output, e.g. 30000 or 128k
    #[arg(short, long, value_parser = parse_tokens, default_value = "50k")]
    tokens: usize,

    /// How much detail to keep [default: the most detailed one that fits]
    #[arg(short, long)]
    preset: Option<PresetArg>,

    /// What you will work on; matching files stay in full and come first
    #[arg(short, long, value_name = "WORDS")]
    focus: Option<String>,

    /// Include test files
    #[arg(long)]
    include_tests: bool,

    /// Copy the result to the clipboard
    #[arg(short, long)]
    copy: bool,

    /// Print nothing except errors
    #[arg(short, long)]
    quiet: bool,

    /// List every file with its detail level and token count
    #[arg(short, long)]
    verbose: bool,

    /// Print the statistics as JSON
    #[arg(long)]
    json: bool,

    /// Report what would happen without writing or copying
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
struct InspectArgs {
    /// Folder, Git URL, or GitHub name such as owner/repo
    #[arg(default_value = ".")]
    source: String,

    /// Show every file instead of the first 40
    #[arg(short, long)]
    all: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum PresetArg {
    /// All code in full, only large data files shortened
    Light,
    /// Short functions in full, long bodies folded
    Medium,
    /// Signatures, types and doc comments
    Aggressive,
    /// Outline: one line per symbol, with line numbers
    Ultra,
}

impl From<PresetArg> for Preset {
    fn from(p: PresetArg) -> Preset {
        match p {
            PresetArg::Light => Preset::Light,
            PresetArg::Medium => Preset::Medium,
            PresetArg::Aggressive => Preset::Aggressive,
            PresetArg::Ultra => Preset::Ultra,
        }
    }
}

fn parse_tokens(text: &str) -> Result<usize, String> {
    let clean = text.trim().to_lowercase().replace([',', '_'], "");
    let (digits, factor) = match clean.strip_suffix('k') {
        Some(digits) => (digits, 1_000),
        None => (clean.as_str(), 1),
    };
    let tokens = digits.parse::<usize>().map_err(|_| "use a number such as 30000 or 128k".to_string())? * factor;
    if tokens < MIN_TOKENS {
        return Err(format!("too small, the minimum is {MIN_TOKENS}"));
    }
    Ok(tokens)
}

// ─── Terminal output ────────────────────────────────────────────────────────
// Everything for people goes to stderr, so stdout only ever holds the result.

fn s<D>(value: D) -> StyledObject<D> {
    style(value).for_stderr()
}

fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn plural(n: usize, word: &str) -> String {
    format!("{} {word}{}", grouped(n), if n == 1 { "" } else { "s" })
}

fn bar(percent: usize) -> String {
    let filled = (percent.min(100) + 5) / 10;
    format!("{}{}", "█".repeat(filled), "░".repeat(10 - filled))
}

fn spinner(message: String) -> ProgressBar {
    let sp = ProgressBar::new_spinner();
    sp.set_style(ProgressStyle::with_template("  {spinner:.cyan} {msg}").expect("valid template"));
    sp.set_message(message);
    sp.enable_steady_tick(Duration::from_millis(80));
    sp
}

fn print_summary(stats: &GenerationStats, destination: &str) {
    eprintln!("\n  {} {}  {}", s("✔").green().bold(), s(&stats.project).bold(), destination);

    let ratio = stats.source_tokens as f64 / stats.total_tokens.max(1) as f64;
    let size = if ratio >= 1.05 { format!("{ratio:.1}× smaller") } else { "nothing had to be cut".to_string() };
    eprintln!(
        "\n  Tokens   {} → {}   {}",
        grouped(stats.source_tokens),
        s(grouped(stats.total_tokens)).bold(),
        s(size).green()
    );
    let used = stats.total_tokens * 100 / stats.token_budget.max(1);
    eprintln!("  Budget   {} {used}% of {}", s(bar(used)).cyan(), grouped(stats.token_budget));
    let chosen = if stats.automatic_preset { " (picked for you)" } else { "" };
    let describe = Preset::from_name(&stats.preset_name).map_or("", Preset::describe);
    eprintln!("  Preset   {}{chosen}, {describe}", s(&stats.preset_name).bold());

    let mut details: Vec<(&str, usize)> = Vec::new();
    for file in &stats.file_details {
        let label = file.detail.split(',').next().unwrap_or("");
        match details.iter_mut().find(|d| d.0 == label) {
            Some(d) => d.1 += 1,
            None => details.push((label, 1)),
        }
    }
    details.sort_by_key(|d| std::cmp::Reverse(d.1));
    let details: Vec<String> = details.iter().map(|(d, n)| format!("{n} {d}")).collect();
    eprintln!("  Files    {} shown: {}", grouped(stats.files_included), details.join(", "));

    let mut reasons: Vec<(OmitReason, usize)> = Vec::new();
    for o in stats.omitted.iter().filter(|o| o.reason != OmitReason::Empty) {
        match reasons.iter_mut().find(|r| r.0 == o.reason) {
            Some(r) => r.1 += 1,
            None => reasons.push((o.reason, 1)),
        }
    }
    reasons.sort();
    if !reasons.is_empty() {
        let text: Vec<String> = reasons.iter().map(|(r, n)| format!("{n} {}", r.label())).collect();
        eprintln!("  {}", s(format!("Left out {}", text.join(", "))).dim());
    }
    if !stats.focus_files.is_empty() {
        eprintln!("  Focus    {}", stats.focus_files.join(", "));
    }
    eprintln!();

    if stats.secrets_removed > 0 {
        eprintln!(
            "  {} Removed {} from the output. Check whether it should be in the repository at all.",
            s("!").yellow().bold(),
            plural(stats.secrets_removed, "possible secret")
        );
    }
    let has = |reason| reasons.iter().any(|r| r.0 == reason);
    if stats.tokens_for_full_preset > stats.token_budget {
        let suggestion = stats.tokens_for_full_preset.div_ceil(1000);
        eprintln!(
            "  {} Less important files were shortened to fit. For all of them at {}: {}",
            s("Tip").cyan(),
            stats.preset_name,
            s(format!("-t {suggestion}k")).bold()
        );
        if stats.focus_files.is_empty() {
            eprintln!("  {} Working on one part? Try {}", s("Tip").cyan(), s("--focus \"words about it\"").bold());
        }
    } else if has(OmitReason::Test) && used < 70 {
        eprintln!("  {} There is room for the tests: {}", s("Tip").cyan(), s("--include-tests").bold());
    }
}

fn print_files(stats: &GenerationStats) {
    eprintln!("\n  {:>7}  {:>5}  {:<11} {:<24} FILE", "TOKENS", "USED", "ROLE", "DETAIL");
    for f in &stats.file_details {
        let detail = f.detail.split(',').next().unwrap_or("");
        let used = if f.used_by > 0 { f.used_by.to_string() } else { "-".into() };
        eprintln!("  {:>7}  {:>5}  {:<11} {:<24} {}", grouped(f.tokens), used, f.role, detail, f.path);
    }
    for o in &stats.omitted {
        eprintln!(
            "  {}",
            s(format!("{:>7}  {:>5}  {:<11} {:<24} {}", "-", "-", "left out", o.reason.label(), o.path)).dim()
        );
    }
}

// ─── Commands ───────────────────────────────────────────────────────────────

fn wizard() -> anyhow::Result<GenerateArgs> {
    let theme = ColorfulTheme::default();
    eprintln!("\n  {}  {}\n", s("repomd").cyan().bold(), s("Enter accepts the default").dim());

    let source: String = Input::with_theme(&theme)
        .with_prompt("Folder or GitHub repository (owner/repo)")
        .default(".".to_string())
        .interact_text()?;

    let focus: String = Input::with_theme(&theme)
        .with_prompt("What will you work on? Empty for the whole project")
        .allow_empty(true)
        .interact_text()?;

    let budgets = [
        (50_000, "50k   fits every current chat model"),
        (20_000, "20k   short and cheap"),
        (120_000, "120k  more detail"),
        (200_000, "200k  for models with a very long context"),
    ];
    let budget = Select::with_theme(&theme)
        .with_prompt("How long may the result be, in tokens?")
        .items(&budgets.map(|b| b.1))
        .default(0)
        .interact()?;

    let destination = Select::with_theme(&theme)
        .with_prompt("Where should it go?")
        .items(&["repo.md", "Clipboard", "Both"])
        .default(0)
        .interact()?;

    Ok(GenerateArgs {
        source,
        output: (destination != 1).then(|| PathBuf::from("repo.md")),
        tokens: budgets[budget].0,
        preset: None,
        focus: Some(focus).filter(|f| !f.trim().is_empty()),
        include_tests: false,
        copy: destination >= 1,
        quiet: false,
        verbose: false,
        json: false,
        dry_run: false,
    })
}

fn generate(args: GenerateArgs) -> anyhow::Result<()> {
    let to_stdout = args.output.as_ref().is_some_and(|o| o.as_os_str() == "-");
    if to_stdout && args.json {
        anyhow::bail!("--json and --output - both need standard output, use only one of them");
    }
    let file = match &args.output {
        _ if to_stdout => None,
        Some(path) => Some(path.clone()),
        None if args.copy => None,
        None => Some(PathBuf::from("repo.md")),
    };
    let talk = !args.quiet && !args.json;

    let progress = talk.then(|| spinner(format!("Reading {}", args.source)));
    let result = generate_with_stats(Config {
        source: Some(args.source.clone()),
        target_tokens: Some(args.tokens),
        preset: args.preset.map(|p| Preset::from(p).level()),
        output_path: file.clone(),
        include_tests: args.include_tests,
        focus: args.focus.clone(),
    });
    if let Some(progress) = progress {
        progress.finish_and_clear();
    }
    let result = result?;

    let mut destination = Vec::new();
    let mut copied = false;
    if args.dry_run {
        destination.push("dry run, nothing written".to_string());
    } else {
        if let Some(path) = &file {
            std::fs::write(path, &result.markdown)
                .map_err(|e| anyhow::anyhow!("Could not write {}: {e}", path.display()))?;
            destination.push(format!("written to {}", path.display()));
        }
        if to_stdout {
            match std::io::stdout().write_all(result.markdown.as_bytes()) {
                // `repomd -o - | head` closes the pipe early; that is not an error.
                Err(e) if e.kind() != ErrorKind::BrokenPipe => return Err(e.into()),
                _ => destination.push("printed".to_string()),
            }
        }
        if args.copy {
            match arboard::Clipboard::new().and_then(|mut c| c.set_text(result.markdown.clone())) {
                Ok(()) => {
                    copied = true;
                    destination.push("copied to the clipboard".to_string());
                }
                // Losing the only copy of the result must not look like success.
                Err(e) if file.is_none() && !to_stdout => {
                    anyhow::bail!("Could not use the clipboard: {e}\nWrite a file instead with -o repo.md")
                }
                Err(e) => eprintln!("  {} Could not use the clipboard: {e}", s("!").yellow().bold()),
            }
        }
    }

    if args.json {
        let mut json = serde_json::to_value(&result.stats)?;
        json["output_file"] = file.as_ref().filter(|_| !args.dry_run).map(|p| p.display().to_string()).into();
        json["clipboard"] = copied.into();
        println!("{}", serde_json::to_string_pretty(&json)?);
    } else if talk {
        if args.verbose {
            print_files(&result.stats);
        }
        print_summary(&result.stats, &destination.join(", "));
    }
    Ok(())
}

fn inspect(args: InspectArgs) -> anyhow::Result<()> {
    let progress = spinner(format!("Reading {}", args.source));
    let scan = repomd_core::resolve_source(&args.source).and_then(|source| repomd_core::ingest::scan(&source.path));
    progress.finish_and_clear();
    let scan = scan?;

    println!("{:>5}  {:>7}  {:<11}  FILE", "SCORE", "USED BY", "ROLE");
    let shown = if args.all { scan.files.len() } else { 40 };
    for f in scan.files.iter().take(shown) {
        println!("{:>5.0}  {:>7}  {:<11}  {}", f.score * 100.0, f.used_by, f.role.label(), f.path);
    }
    if scan.files.len() > shown {
        println!("… {} more, use --all to see them", scan.files.len() - shown);
    }
    if !scan.omitted.is_empty() {
        println!("\nLeft out:");
        for o in scan.omitted.iter().take(shown) {
            println!("  {:<24}  {}", o.reason.label(), o.path);
        }
        if scan.omitted.len() > shown {
            println!("  … {} more", scan.omitted.len() - shown);
        }
    }
    println!("\nScore: role of the file, how many files import it, and how much logic it holds.");
    Ok(())
}

fn show_config() {
    println!("Defaults\n  tokens   {}\n  output   repo.md\n  tests    left out\n  preset   the most detailed one that fits\n", grouped(DEFAULT_TOKENS));
    println!("Presets");
    for p in Preset::ALL {
        println!("  {:<11} {}", p.name(), p.describe());
    }
}

fn show_update() {
    println!("You have repomd {}.\n", env!("CARGO_PKG_VERSION"));
    println!("To install the newest version from GitHub:");
    println!("  cargo install --git https://github.com/Ardelyo/repomd repomd --force");
}

fn main() {
    let no_arguments = std::env::args_os().len() == 1;
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Commands::Generate(args)) => generate(args),
        Some(Commands::Inspect(args)) => inspect(args),
        Some(Commands::Config) => {
            show_config();
            Ok(())
        }
        Some(Commands::Update) => {
            show_update();
            Ok(())
        }
        None if no_arguments && Term::stdout().is_term() => wizard().and_then(generate),
        None => generate(cli.generate),
    };
    if let Err(error) = result {
        eprintln!("{} {error}", s("error:").red().bold());
        std::process::exit(1);
    }
}
