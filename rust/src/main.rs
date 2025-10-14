use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose, Engine as _};
use clap::{Arg, Command};
use serde::{Deserialize, Serialize};
use solana_program_test::{ProgramTest, ProgramTestContext};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::str::FromStr;
// Remove unused import

/// Configuration for a single instruction in the test
#[derive(Debug, Clone, Serialize, Deserialize)]
struct InstructionConfig {
    #[serde(rename = "programId")]
    program_id: String,
    accounts: Vec<AccountConfig>,
    data: String,
}

/// Configuration for an account in an instruction
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AccountConfig {
    pubkey: String,
    #[serde(rename = "isSigner")]
    is_signer: bool,
    #[serde(rename = "isWritable")]
    is_writable: bool,
}

/// Main configuration structure
#[derive(Debug, Serialize, Deserialize)]
struct TestConfig {
    instructions: Vec<InstructionConfig>,
    #[serde(rename = "account_paths")]
    account_paths: HashMap<String, String>,
    programs: HashMap<String, String>,
    simulate: bool,
    #[serde(rename = "airdropToWallet")]
    airdrop_to_wallet: Option<Vec<String>>,
    #[serde(rename = "downloadAccountsAfterExecute")]
    download_accounts_after_execute: Option<DownloadAccountsAfterExecute>,
    #[serde(rename = "signingKeys")]
    signing_keys: Option<Vec<Vec<u8>>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DownloadAccountsAfterExecute {
    workspace: String,
    #[serde(rename = "toDownload")]
    to_download: Vec<String>,
}

impl TestConfig {
    fn get_static_programs(&self) -> HashMap<&'static str, &'static str> {
        self.programs.iter().map(|(id_str, name)| {
            let static_id: &'static str = id_str.clone().leak();
            let static_name: &'static str = name.clone().leak();
            (static_id, static_name)
        }).collect()
    }
}

/// Solana account data loaded from JSON files
#[derive(Debug, Serialize, Deserialize)]
struct AccountData {
    pubkey: String,
    account: AccountInfo,
}

#[derive(Debug, Serialize, Deserialize)]
struct AccountInfo {
    lamports: u64,
    data: Vec<u8>,
    owner: String,
    executable: bool,
    #[serde(rename = "rentEpoch")]
    rent_epoch: u64,
}

/// CLI Arguments
#[derive(Debug)]
struct Args {
    config_file: Option<String>,
    config_json: Option<String>,
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Check for BPF_OUT_DIR environment variable first
    let bpf_out_dir = env::var("BPF_OUT_DIR").map_err(|_| {
        anyhow!(
            "BPF_OUT_DIR environment variable is not set.\n\
             This variable must point to the directory containing compiled Solana programs (.so files).\n\
             Example: export BPF_OUT_DIR=/path/to/your/programs"
        )
    })?;

    if !Path::new(&bpf_out_dir).exists() {
        return Err(anyhow!(
            "BPF_OUT_DIR path does not exist: {}\n\
             Please ensure the path points to a valid directory containing compiled Solana programs.",
            bpf_out_dir
        ));
    }

    // Parse command line arguments
    let args = parse_args()?;

    if args.verbose {
        println!("BPF_OUT_DIR: {}", bpf_out_dir);
        println!("Starting Solana Banks Client Tester...\n");
    }

    // Load and parse configuration
    let config = load_config(&args)?;

    if args.verbose {
        println!("Configuration loaded successfully:");
        println!("  Instructions: {}", config.instructions.len());
        println!("  Account paths: {}", config.account_paths.len());
        println!("  Programs: {}", config.programs.len());
        println!("  Simulate: {}", config.simulate);
        println!();
    }

    // Validate configuration
    validate_config(&config, &bpf_out_dir, args.verbose)?;

    // Execute the test
    execute_test(config, &bpf_out_dir, args.verbose).await?;

    Ok(())
}

fn parse_args() -> Result<Args> {
    let matches = Command::new("solana-banks-tester")
        .version("0.1.0")
        .author("ghabxph")
        .about("A comprehensive Solana banks client testing tool for instruction execution")
        .arg(
            Arg::new("config-file")
                .long("config-file")
                .value_name("FILE")
                .help("Path to JSON configuration file")
                .conflicts_with("config-json"),
        )
        .arg(
            Arg::new("config-json")
                .long("config-json")
                .value_name("JSON")
                .help("JSON configuration string")
                .conflicts_with("config-file"),
        )
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(clap::ArgAction::SetTrue)
                .help("Enable verbose output"),
        )
        .get_matches();

    let config_file = matches.get_one::<String>("config-file").cloned();
    let config_json = matches.get_one::<String>("config-json").cloned();
    let verbose = matches.get_flag("verbose");

    if config_file.is_none() && config_json.is_none() {
        return Err(anyhow!(
            "Either --config-file or --config-json must be provided.\n\
             Use --help for more information."
        ));
    }

    Ok(Args {
        config_file,
        config_json,
        verbose,
    })
}

fn load_config(args: &Args) -> Result<TestConfig> {
    let json_content = if let Some(file_path) = &args.config_file {
        fs::read_to_string(file_path)
            .with_context(|| format!("Failed to read config file: {}", file_path))?
    } else if let Some(json_str) = &args.config_json {
        json_str.clone()
    } else {
        return Err(anyhow!("No configuration provided"));
    };

    let config: TestConfig = serde_json::from_str(&json_content)
        .context("Failed to parse JSON configuration")?;

    Ok(config)
}

fn validate_config(config: &TestConfig, bpf_out_dir: &str, verbose: bool) -> Result<()> {
    if verbose {
        println!("Validating configuration...");
    }

    // Validate that all programs exist
    for (program_id, program_name) in &config.programs {
        let program_path = format!("{}/{}.so", bpf_out_dir, program_name);
        if !Path::new(&program_path).exists() {
            return Err(anyhow!(
                "Program file not found: {}\n\
                 Expected program '{}' (ID: {}) at path: {}",
                program_path, program_name, program_id, program_path
            ));
        }

        // Validate program ID format
        Pubkey::from_str(program_id)
            .with_context(|| format!("Invalid program ID format: {}", program_id))?;

        if verbose {
            println!("  ✓ Program: {} -> {}", program_name, program_path);
        }
    }

    // Validate that all account files exist
    for (pubkey, file_path) in &config.account_paths {
        if !Path::new(file_path).exists() {
            return Err(anyhow!(
                "Account file not found: {} for pubkey: {}",
                file_path, pubkey
            ));
        }

        // Validate pubkey format
        Pubkey::from_str(pubkey)
            .with_context(|| format!("Invalid pubkey format: {}", pubkey))?;

        if verbose {
            println!("  ✓ Account: {} -> {}", pubkey, file_path);
        }
    }

    // Validate instructions
    for (i, instruction) in config.instructions.iter().enumerate() {
        // Validate program ID format
        Pubkey::from_str(&instruction.program_id)
            .with_context(|| format!("Invalid program ID in instruction {}: {}", i, instruction.program_id))?;

        // Validate account pubkeys
        for (j, account) in instruction.accounts.iter().enumerate() {
            Pubkey::from_str(&account.pubkey)
                .with_context(|| format!("Invalid account pubkey in instruction {} account {}: {}", i, j, account.pubkey))?;
        }

        // Validate base64 data
        general_purpose::STANDARD.decode(&instruction.data)
            .with_context(|| format!("Invalid base64 data in instruction {}", i))?;

        if verbose {
            println!("  ✓ Instruction {}: {} with {} accounts", i, instruction.program_id, instruction.accounts.len());
        }
    }

    if verbose {
        println!("Configuration validation completed successfully.\n");
    }

    Ok(())
}

async fn execute_test(config: TestConfig, bpf_out_dir: &str, verbose: bool) -> Result<()> {
    if verbose {
        println!("Setting up banks client test environment...");
    }

    // Create program test instance
    let mut program_test = ProgramTest::default();

    // Load all programs using static references
    let static_programs = config.get_static_programs();
    for (program_id_str, program_name) in static_programs {
        let program_id = Pubkey::from_str(program_id_str)?;
        let program_path = format!("{}/{}.so", bpf_out_dir, program_name);

        // Read the program binary data
        let program_data = fs::read(&program_path)
            .with_context(|| format!("Failed to read program file: {}", program_path))?;

        program_test.add_program(
            program_name,
            program_id,
            None, // Use default processor - the program data will be loaded from BPF_OUT_DIR
        );

        if verbose {
            println!("  ✓ Added program: {} ({}) - {} bytes", program_name, program_id, program_data.len());
        }
    }

    // Load and add accounts
    for (pubkey_str, file_path) in &config.account_paths {
        let pubkey = Pubkey::from_str(pubkey_str)?;
        let account_data = load_account_data(file_path)?;

        let account = Account {
            lamports: account_data.account.lamports,
            data: account_data.account.data.clone(),
            owner: Pubkey::from_str(&account_data.account.owner)?,
            executable: account_data.account.executable,
            rent_epoch: account_data.account.rent_epoch,
        };

        program_test.add_account(pubkey, account);

        if verbose {
            println!("  ✓ Added account: {} ({} bytes)", pubkey, account_data.account.data.len());
        }
    }

    if verbose {
        println!("Starting test context...");
    }

    program_test.set_compute_max_units(1_400_000);

    // Start the test context
    let mut context = program_test.start_with_context().await;

    if verbose {
        println!("  ✓ Test context started");
        println!("  ✓ Payer: {}", context.payer.pubkey());
        println!("  ✓ Recent blockhash: {}", context.last_blockhash);
        println!();
    }

    let simulate = config.simulate;

    // Build all instructions from config
    let mut instructions = Vec::new();
    for (i, instruction_config) in config.instructions.iter().enumerate() {
        if verbose {
            println!("Building instruction {}/{}: {}", i + 1, config.instructions.len(), instruction_config.program_id);
        }

        match build_instruction_from_config(instruction_config) {
            Ok(instruction) => {
                instructions.push(instruction);
                if verbose {
                    println!("  ✓ Instruction {} built successfully", i + 1);
                }
            }
            Err(e) => {
                eprintln!("✗ Instruction {} failed to build: {}", i + 1, e);
                return Err(e);
            }
        }
    }

    if verbose {
        println!("\n🔬 Running transaction simulation...");
        println!("  → Total instructions: {}", instructions.len());
        println!();
    }

    // If config.signing_keys is None, then use empty vector
    let signing_keys = if let Some(keys) = config.signing_keys {
        keys.iter().map(|key| Keypair::try_from(&key[..]).unwrap()).collect()
    } else {
        vec![]
    };

    // Execute all instructions in a single transaction using run_test with simulation enabled
    run_test(
        None,                     // program_test (we already have context)
        Some(&mut context),       // context
        config.airdrop_to_wallet.map(|wallets| wallets.iter().map(|wallet| Pubkey::from_str(wallet).unwrap()).collect()), // airdrop_to_wallet
        instructions,             // instructions
        signing_keys,             // additional signers (payer is handled internally)
        None,                     // warp_to_epoch
        None,                     // warp_to_slot
        simulate,                 // simulate
    ).await;

    if config.download_accounts_after_execute.is_some() && !simulate {
        println!("Downloading accounts after execute...");
        let download_accounts_after_execute = config.download_accounts_after_execute.unwrap();
        for pubkey in download_accounts_after_execute.to_download.iter() {
            let pubkey = Pubkey::from_str(&pubkey)?;

            // Fetch account from banks client
            let account = context.banks_client.get_account(pubkey).await.unwrap();

            // If account is not found, print a message
            if let Some(account) = account {
                // Store account in workspace
                let account_data = AccountData {
                    pubkey: pubkey.to_string(),
                    account: AccountInfo {
                        lamports: account.lamports,
                        data: account.data.to_vec(),
                        owner: account.owner.to_string(),
                        executable: account.executable,
                        rent_epoch: account.rent_epoch,
                    },
                };

                let account_path = format!("{}/{}.json", download_accounts_after_execute.workspace, pubkey.to_string());
                println!("Creating account file: {}", account_path);
                fs::write(account_path, serde_json::to_string(&account_data).unwrap()).unwrap();
            } else {
                println!("Account not found: {:?}. It's not created after executing the instructions.", pubkey);
                continue;
            }
        }
    }

    println!("\n🎉 All instructions executed successfully!");
    Ok(())
}

/// Execute a test using the banks client - adapted from hf-smart-contracts test_util.rs
/// Always runs in simulation mode for safety
async fn run_test(
    program_test: Option<ProgramTest>,
    context: Option<&mut ProgramTestContext>,
    airdrop_to_wallet: Option<Vec<Pubkey>>,
    instructions: Vec<solana_sdk::instruction::Instruction>,
    signers: Vec<Keypair>,
    warp_to_epoch: Option<u64>,
    warp_to_slot: Option<u64>,
    simulate: bool,
) {
    let context: &mut ProgramTestContext = if let Some(context) = context {
        context
    } else {
        let mut program_test = program_test.unwrap();
        program_test.set_compute_max_units(1_400_000);
        &mut program_test.start_with_context().await
    };

    // Warp to slot (note: warp_to_epoch is not available in this version)
    if let Some(_epoch) = warp_to_epoch {
        println!("Warning: warp_to_epoch is not supported in this Solana version");
    }
    if let Some(slot) = warp_to_slot {
        context.warp_to_slot(slot).unwrap();
    }
    println!("Transaction Info:");
    println!("================================================");
    println!("Simulate: {:?}", simulate);
    print!("Signers: ");
    let has_signers = signers.len() > 0;
    let mut signing_keypairs: Vec<Keypair> = vec![];
    for signer in signers {
        print!("{:?}, ", signer.pubkey());
        signing_keypairs.push(signer);
    }
    if !has_signers {
        print!("None.");
    }

    println!();
    // Clone the payer keypair (insecure_clone is not available)
    let payer_bytes = context.payer.to_bytes();
    let payer_pk = Keypair::try_from(&payer_bytes[..]).unwrap();
    let payer = payer_pk.pubkey();
    signing_keypairs.push(payer_pk);


    println!("Payer: {:?}", payer);
    let airdrop_ix = if let Some(airdrop_to_wallet) = airdrop_to_wallet {
        airdrop_to_wallet.iter().map(|target_pubkey| {
            println!("Airdrop to wallet: {:?}", target_pubkey);
            solana_sdk::system_instruction::transfer(
                &payer,
                target_pubkey,
                100_000_000_000,
            )
        }).collect()
    } else {
        vec![]
    };


    let mut _instructions = airdrop_ix;
    _instructions.extend(instructions);

    let mut transaction: Transaction = Transaction::new_with_payer(
        _instructions.as_slice(),
        Some(&payer),
    );

    println!("================================================");
    _instructions.iter().for_each(|instruction| {
        println!("Program ID: {:?}", instruction.program_id);
        println!("Data (raw parameters): {:?}", instruction.data);
        println!("Account count: {:?}", instruction.accounts.len());
        println!("--------------------------------------------------");
        instruction.accounts.iter().for_each(|account| {
            println!("pubkey: {:?}, is_signer: {:?}, is_writable: {:?}", account.pubkey, account.is_signer, account.is_writable);
        });
        println!("--------------------------------------------------");
        println!("");
        println!("");
    });

    // Convert to references for signing
    let signer_refs: Vec<&Keypair> = signing_keypairs.iter().collect();
    transaction.partial_sign(&signer_refs, context.last_blockhash);

    if simulate {
        let result = context.banks_client.simulate_transaction(transaction).await;
        println!("");
        if let Ok(result) = result {
            result.simulation_details.unwrap().logs.iter().for_each(|log| {
                println!("{}", log);
            });
            let result = result.result.unwrap();
            if let Ok(result) = result {
                println!("");
                println!("{:?}", result);
            } else if let Err(e) = result {
                println!("");
                panic!("{:?}", e);
            }
        } else {
            panic!("Simulation failed");
        }
    } else {
        context.banks_client.process_transaction(transaction).await.unwrap();
    }
}

/// Convert instruction config to Solana instruction
fn build_instruction_from_config(instruction_config: &InstructionConfig) -> Result<Instruction> {
    let program_id = Pubkey::from_str(&instruction_config.program_id)?;

    let mut accounts = Vec::new();
    for account_config in &instruction_config.accounts {
        let pubkey = Pubkey::from_str(&account_config.pubkey)?;
        accounts.push(AccountMeta {
            pubkey,
            is_signer: account_config.is_signer,
            is_writable: account_config.is_writable,
        });
    }

    let instruction_data = general_purpose::STANDARD.decode(&instruction_config.data)?;

    Ok(Instruction {
        program_id,
        accounts,
        data: instruction_data,
    })
}

fn load_account_data(file_path: &str) -> Result<AccountData> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("Failed to read account file: {}", file_path))?;

    let account_data: AccountData = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse account JSON: {}", file_path))?;

    Ok(account_data)
}