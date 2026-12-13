mod commands;
mod templates;

use clap::{Parser, Subcommand};
use console::style;

#[derive(Parser)]
#[command(
    name = "syntara",
    version,
    about = "Syntara Framework - Production-grade, security-first web framework"
)]
pub struct SyntaraCli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new Syntara project
    New {
        /// Project name
        name: String,
        /// Skip interactive prompts and use defaults
        #[arg(long)]
        defaults: bool,
    },
    /// Generate a component (controller, model, migration, etc.)
    #[command(alias = "g")]
    Generate {
        #[command(subcommand)]
        component: GenerateComponent,
    },
    /// Start the development server
    Serve {
        /// Port to listen on
        #[arg(short, long, default_value = "3000")]
        port: u16,
        /// Host to bind to
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        /// Enable hot reload
        #[arg(long, default_value = "true")]
        reload: bool,
    },
    /// Build for production
    Build {
        /// Target triple for cross-compilation
        #[arg(long)]
        target: Option<String>,
        /// Generate Dockerfile
        #[arg(long)]
        docker: bool,
        /// Enable link-time optimization
        #[arg(long)]
        lto: bool,
    },
    /// Run tests
    Test {
        /// Filter tests by name
        #[arg(short, long)]
        filter: Option<String>,
        /// Generate coverage report
        #[arg(long)]
        coverage: bool,
        /// Watch for changes and re-run
        #[arg(short, long)]
        watch: bool,
    },
    /// Database management commands
    Db {
        #[command(subcommand)]
        action: DbAction,
    },
    /// List all registered routes
    Routes {
        /// Output as JSON
        #[arg(long)]
        json: bool,
        /// Filter by method (GET, POST, etc.)
        #[arg(short, long)]
        method: Option<String>,
    },
    /// Cryptography utilities
    Crypto {
        #[command(subcommand)]
        action: CryptoAction,
    },
    /// Application key management
    Key {
        #[command(subcommand)]
        action: KeyAction,
    },
    /// Display framework and system information
    Info,
    /// Initialize Syntara in an existing project
    Init {
        /// Skip interactive prompts
        #[arg(long)]
        defaults: bool,
    },
    /// Remove build artifacts and caches
    Clean {
        /// Also remove node_modules and target directory
        #[arg(long)]
        all: bool,
    },
    /// Check for framework updates
    Update {
        /// Only check, don't update
        #[arg(long)]
        check: bool,
    },
    /// Lint project code
    Lint {
        /// Automatically fix issues
        #[arg(long)]
        fix: bool,
    },
    /// Format project code
    #[command(alias = "fmt")]
    Format {
        /// Check only, don't modify files
        #[arg(long)]
        check: bool,
    },
    /// Diagnose common issues
    Doctor,
    /// Environment variable management
    Env {
        #[command(subcommand)]
        action: EnvAction,
    },
    /// Deployment utilities
    Deploy {
        #[command(subcommand)]
        action: DeployAction,
    },
    /// Manage plugins
    Plugin {
        #[command(subcommand)]
        action: PluginAction,
    },
    /// Infrastructure management (Docker, Terraform, Ansible)
    Infra {
        #[command(subcommand)]
        action: InfraAction,
    },
}

#[derive(Subcommand)]
pub enum GenerateComponent {
    /// Generate a controller
    Controller {
        name: String,
        #[arg(long)]
        api: bool,
    },
    /// Generate a model
    Model {
        name: String,
        #[arg(long)]
        migration: bool,
    },
    /// Generate a database migration
    Migration { name: String },
    /// Generate a middleware
    Middleware { name: String },
    /// Generate a service
    Service { name: String },
    /// Generate an auth guard
    Guard { name: String },
    /// Generate a module (controller + service + model)
    Module { name: String },
    /// Generate a database seeder
    Seed { name: String },
    /// Generate a model factory (fake-row generator for seeders)
    Factory { name: String },
    /// Generate a test file
    Test { name: String },
    /// Generate a full CRUD resource (controller + model + migration + routes + tests)
    Resource {
        name: String,
        #[arg(long)]
        api: bool,
    },
    /// Generate a data transfer object
    Dto { name: String },
    /// Generate a custom validator
    Validator { name: String },
    /// Generate an event
    Event { name: String },
    /// Generate an event listener
    Listener {
        name: String,
        /// Event to listen for
        #[arg(long)]
        event: Option<String>,
    },
    /// Generate a background job
    Job { name: String },
    /// Generate a mailer
    Mail { name: String },
    /// Generate a WebSocket channel
    Channel { name: String },
    /// Generate a navbar component (frontend)
    Navbar { name: Option<String> },
    /// Generate a sidebar component (frontend)
    Sidebar { name: Option<String> },
    /// Generate a header component (frontend)
    Header { name: Option<String> },
    /// Generate a footer component (frontend)
    Footer { name: Option<String> },
    /// Generate a sign-in page (frontend)
    #[command(alias = "login")]
    Signin { name: Option<String> },
    /// Generate a sign-up page (frontend)
    #[command(alias = "register")]
    Signup { name: Option<String> },
    // ── UI Components ──
    /// Generate a button component
    Button,
    /// Generate an input component
    Input,
    /// Generate a textarea component
    Textarea,
    /// Generate a select/dropdown component
    Select,
    /// Generate a checkbox component
    Checkbox,
    /// Generate a radio button group component
    Radio,
    /// Generate a toggle switch component
    Switch,
    /// Generate a range slider component
    Slider,
    /// Generate a date picker component
    #[command(alias = "date-picker")]
    Datepicker,
    /// Generate a time picker component
    #[command(alias = "time-picker")]
    Timepicker,
    /// Generate a file upload component
    #[command(alias = "file-upload")]
    Fileupload,
    /// Generate a search input component
    Search,
    /// Generate a label component
    Label,
    /// Generate a tooltip component
    Tooltip,
    /// Generate a badge component
    Badge,
    /// Generate an avatar component
    Avatar,
    /// Generate a spinner/loading component
    Spinner,
    /// Generate a progress bar component
    Progress,
    /// Generate a skeleton loader component
    Skeleton,
}

#[derive(Subcommand)]
pub enum DbAction {
    /// Run pending migrations
    Migrate {
        /// Run a specific migration
        #[arg(long)]
        step: Option<u32>,
    },
    /// Rollback the last migration batch
    Rollback {
        /// Number of batches to rollback
        #[arg(long, default_value = "1")]
        steps: u32,
    },
    /// Drop all tables and re-migrate
    Reset,
    /// Reset and re-seed the database
    Refresh,
    /// Run database seeders
    Seed {
        /// Run a specific seeder class
        #[arg(long)]
        class: Option<String>,
    },
    /// Show migration status
    Status,
    /// Create the database
    Create,
    /// Drop the database
    Drop {
        /// Skip confirmation prompt
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum CryptoAction {
    /// Benchmark hashing algorithms
    Benchmark,
    /// Hash a password
    Hash {
        password: String,
        /// Algorithm: argon2, bcrypt, scrypt
        #[arg(short, long, default_value = "argon2")]
        algorithm: String,
    },
    /// Verify a password against a hash
    Verify { password: String, hash: String },
    /// Generate post-quantum keypair
    PqcKeygen {
        /// Algorithm: kyber, dilithium
        #[arg(short, long, default_value = "kyber")]
        algorithm: String,
        /// Output directory
        #[arg(short, long, default_value = ".")]
        output: String,
    },
    /// Encrypt data with app key
    Encrypt { data: String },
    /// Decrypt data with app key
    Decrypt { data: String },
    /// Audit project cryptography configuration
    Audit,
}

#[derive(Subcommand)]
pub enum KeyAction {
    /// Generate a new application key
    Generate {
        /// Only display the key, don't write to .env
        #[arg(long)]
        show: bool,
        /// Overwrite existing key without confirmation
        #[arg(long)]
        force: bool,
    },
    /// Rotate the application key
    Rotate,
    /// Generate a JWT secret key
    Jwt {
        /// Only display the key, don't write to .env
        #[arg(long)]
        show: bool,
        /// Overwrite existing key without confirmation
        #[arg(long)]
        force: bool,
    },
    /// Generate a session secret key
    Session {
        /// Only display the key, don't write to .env
        #[arg(long)]
        show: bool,
        /// Overwrite existing key without confirmation
        #[arg(long)]
        force: bool,
    },
    /// Generate a CSRF secret key
    Csrf {
        /// Only display the key, don't write to .env
        #[arg(long)]
        show: bool,
        /// Overwrite existing key without confirmation
        #[arg(long)]
        force: bool,
    },
    /// Generate all security keys (app + JWT + session + CSRF)
    #[command(alias = "setup")]
    All {
        /// Overwrite existing keys without confirmation
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum EnvAction {
    /// Show current environment variables
    Show,
    /// Set an environment variable
    Set { key: String, value: String },
    /// Remove an environment variable
    Unset { key: String },
    /// Validate the .env file
    Validate,
    /// Create .env from .env.example
    Setup,
}

#[derive(Subcommand)]
pub enum DeployAction {
    /// Generate Docker deployment files
    Docker,
    /// Generate systemd service file
    Systemd {
        /// Service name
        #[arg(long)]
        name: Option<String>,
    },
    /// Generate nginx configuration
    Nginx {
        /// Domain name
        #[arg(long)]
        domain: String,
        /// Enable SSL
        #[arg(long)]
        ssl: bool,
    },
    /// Deploy with Terraform
    Terraform {
        /// Target environment
        #[arg(short, long, default_value = "production")]
        environment: String,
    },
    /// Deploy with Ansible
    Ansible {
        /// Target environment
        #[arg(short, long, default_value = "production")]
        environment: String,
    },
}

#[derive(Subcommand)]
pub enum InfraAction {
    /// Show infrastructure status
    Status,
    /// Start Docker development environment
    DockerUp {
        /// Run in background
        #[arg(short, long)]
        detach: bool,
    },
    /// Stop Docker containers
    DockerDown,
    /// Build production Docker image
    DockerBuild,
    /// View Docker container logs
    DockerLogs {
        /// Follow log output
        #[arg(short, long)]
        follow: bool,
    },
    /// Initialize Terraform
    TfInit,
    /// Plan Terraform changes
    TfPlan,
    /// Apply Terraform infrastructure
    TfApply,
    /// Destroy Terraform infrastructure
    TfDestroy,
    /// Run Ansible provisioning playbook
    AnsibleProvision,
    /// Run Ansible deployment playbook
    AnsibleDeploy,
}

#[derive(Subcommand)]
pub enum PluginAction {
    /// List installed plugins
    List,
    /// Install a plugin
    Add { name: String },
    /// Remove a plugin
    Remove { name: String },
}

#[tokio::main]
async fn main() {
    let cli = SyntaraCli::parse();

    if let Err(e) = run(cli).await {
        eprintln!("{} {}", style("Error:").red().bold(), e);
        std::process::exit(1);
    }
}

async fn run(cli: SyntaraCli) -> anyhow::Result<()> {
    match cli.command {
        Commands::New { name, defaults } => commands::new::execute(&name, defaults).await,
        Commands::Generate { component } => commands::generate::execute(component).await,
        Commands::Serve { port, host, reload } => {
            commands::serve::execute(&host, port, reload).await
        }
        Commands::Build {
            target,
            docker,
            lto,
        } => commands::build::execute(target, docker, lto).await,
        Commands::Test {
            filter,
            coverage,
            watch,
        } => commands::test_cmd::execute(filter, coverage, watch).await,
        Commands::Db { action } => commands::db::execute(action).await,
        Commands::Routes { json, method } => commands::routes::execute(json, method).await,
        Commands::Crypto { action } => commands::crypto_cmd::execute(action).await,
        Commands::Key { action } => commands::key::execute(action).await,
        Commands::Info => commands::info::execute().await,
        Commands::Init { defaults } => commands::init::execute(defaults).await,
        Commands::Clean { all } => commands::clean::execute(all).await,
        Commands::Update { check } => commands::update::execute(check).await,
        Commands::Lint { fix } => commands::lint::execute(fix).await,
        Commands::Format { check } => commands::format::execute(check).await,
        Commands::Doctor => commands::doctor::execute().await,
        Commands::Env { action } => commands::env::execute(action).await,
        Commands::Deploy { action } => commands::deploy::execute(action).await,
        Commands::Plugin { action } => commands::plugin::execute(action).await,
        Commands::Infra { action } => commands::infra::execute(action).await,
    }
}
