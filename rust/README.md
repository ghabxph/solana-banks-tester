# Solana Banks Client Testing Tool

A comprehensive Rust-based CLI tool for testing Solana instructions using the banks client, designed for flexible transaction simulation and testing within the HawkFi SDK ecosystem.

## Overview

This tool allows you to execute any Solana instruction through a simple JSON configuration interface. It's designed to work with the Solana banks client for local testing and simulation of complex DeFi transactions.

## Features

- ✅ **JSON Configuration**: Define instructions, accounts, and programs through simple JSON files
- ✅ **Environment Validation**: Automatic BPF_OUT_DIR validation with clear error messages
- ✅ **Multiple Instructions**: Support for multiple instructions in a single transaction
- ✅ **Account Loading**: Pre-populate the test environment with account data from JSON files
- ✅ **Program Loading**: Automatic loading of compiled Solana programs (.so files)
- ✅ **Comprehensive Logging**: Verbose output mode for detailed transaction analysis
- ✅ **Flexible CLI**: Support for both file-based and direct JSON string input

## Prerequisites

### Environment Setup

**CRITICAL**: The `BPF_OUT_DIR` environment variable must be set before running the tool:

```bash
export BPF_OUT_DIR=/path/to/your/compiled/programs
```

This directory should contain your compiled Solana programs as `.so` files.

### Dependencies

The tool requires the following to be available in your `BPF_OUT_DIR`:
- Compiled Solana programs (`.so` files) that match the program names in your configuration
- Account data files in JSON format (if using account_paths)

## Installation & Building

### Current Status: Dependency Resolution Issue

**⚠️ IMPORTANT NOTE**: There is currently a dependency resolution issue with the latest Solana SDK versions due to edition2024 requirements. This is a known issue with the current Rust toolchain and crates ecosystem.

**Workaround Options:**

1. **Use Nightly Rust** (Recommended):
   ```bash
   rustup install nightly
   rustup default nightly
   cargo +nightly build
   ```

2. **Wait for ecosystem compatibility**: The Rust and crates.io ecosystem is actively working on edition2024 compatibility.

3. **Alternative Approach**: Consider using the existing TypeScript testing infrastructure in the meantime.

### Build Instructions (when dependencies resolve):

```bash
cd /home/gabriel/files/projects/hawksight/hf-sdk/rust-tools
cargo build --release
```

## Usage

### Basic Usage

```bash
# Test with configuration file
solana-banks-tester --config-file examples/sample-config.json

# Test with JSON string
solana-banks-tester --config-json '{"instructions": [...], "account_paths": {...}, "programs": {...}}'

# Enable verbose output
solana-banks-tester --config-file examples/sample-config.json --verbose

# Show help
solana-banks-tester --help
```

### Configuration Format

The tool accepts JSON configuration with the following structure:

**⚠️ IMPORTANT**: All paths in `account_paths` must be **absolute paths**, not relative paths.

```json
{
    "instructions": [
        {
            "programId": "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo",
            "accounts": [
                {
                    "pubkey": "FqGg2Y1FNxMiGd51Q6UETixQWkF5fB92MysbYogRJb3P",
                    "isSigner": true,
                    "isWritable": true
                },
                {
                    "pubkey": "EZiUb6ydWpR3ciizBTJ1J36KCqLyPKVjh4yZEJbs5Uno",
                    "isSigner": false,
                    "isWritable": true
                }
            ],
            "data": "base64-encoded-instruction-data-here"
        }
    ],
    "account_paths": {
        "FqGg2Y1FNxMiGd51Q6UETixQWkF5fB92MysbYogRJb3P": "/home/gabriel/files/projects/hawksight/hf-sdk/rust-tools/examples/sample-account1.json",
        "EZiUb6ydWpR3ciizBTJ1J36KCqLyPKVjh4yZEJbs5Uno": "/home/gabriel/files/projects/hawksight/hf-sdk/rust-tools/examples/sample-account2.json"
    },
    "programs": {
        "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo": "meteora_dlmm_program"
    }
}
```

### Account Data Format

Account JSON files should follow this structure:

```json
{
    "pubkey": "FqGg2Y1FNxMiGd51Q6UETixQWkF5fB92MysbYogRJb3P",
    "account": {
        "lamports": 1000000000,
        "data": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        "owner": "11111111111111111111111111111111",
        "executable": false,
        "rentEpoch": 300
    }
}
```

## Examples

The `examples/` directory contains sample configurations:

- `sample-config.json` - Basic single instruction test
- `multi-instruction-config.json` - Multiple instructions in one transaction
- `sample-account1.json` - Example account data structure
- `sample-account2.json` - Example token account data

### Example Commands

```bash
# Set up environment (adjust path to your programs)
export BPF_OUT_DIR=/home/gabriel/files/projects/hawksight/hf-sdk/hawk-api/test/artifacts

# Run basic test (from rust-tools directory)
./target/release/solana-banks-tester --config-file /home/gabriel/files/projects/hawksight/hf-sdk/rust-tools/examples/sample-config.json --verbose

# Run multi-instruction test (from rust-tools directory)
./target/release/solana-banks-tester --config-file /home/gabriel/files/projects/hawksight/hf-sdk/rust-tools/examples/multi-instruction-config.json --verbose

# Test with inline JSON
solana-banks-tester --config-json '{
    "instructions": [{
        "programId": "11111111111111111111111111111111",
        "accounts": [],
        "data": "dGVzdA=="
    }],
    "account_paths": {},
    "programs": {"11111111111111111111111111111111": "system_program"}
}' --verbose
```

## Architecture

### Core Components

1. **CLI Parsing** (`parse_args`): Handles command line argument parsing with clap
2. **Configuration Loading** (`load_config`): Parses JSON configuration from files or strings
3. **Validation** (`validate_config`): Comprehensive validation of all configuration elements
4. **Banks Client Setup** (`execute_test`): Initializes ProgramTest with programs and accounts
5. **Instruction Execution** (`execute_instruction`): Converts config to Solana instructions and executes

### Error Handling

The tool provides comprehensive error handling with clear, actionable error messages:

- Environment validation (BPF_OUT_DIR checking)
- JSON parsing and validation
- Program file existence verification
- Account file validation
- Pubkey format validation
- Base64 data validation
- Transaction execution error reporting

### Logging

Verbose mode provides detailed information about:
- Environment setup
- Configuration validation results
- Program and account loading
- Transaction construction
- Execution results and signatures

## Integration with HawkFi SDK

This tool is designed to integrate seamlessly with the broader HawkFi development workflow:

- **Program Testing**: Test individual program instructions in isolation
- **Integration Testing**: Test complex multi-program transactions
- **Account State Testing**: Pre-populate test environments with specific account states
- **Regression Testing**: Automated testing of known working configurations

## Future Enhancements

- [ ] Support for multiple signers beyond the payer
- [ ] Transaction log analysis and parsing
- [ ] Account state inspection after execution
- [ ] Batch execution of multiple test configurations
- [ ] Integration with Anchor IDL for automatic instruction generation
- [ ] Support for compressed account data loading

## Troubleshooting

### Common Issues

1. **BPF_OUT_DIR not set**: Ensure the environment variable points to your compiled programs directory
2. **Program not found**: Verify program files exist and match the names in your configuration
3. **Account file not found**: Check that all account file paths are correct and accessible
4. **Invalid base64 data**: Ensure instruction data is properly base64 encoded
5. **Transaction execution failed**: Check that all required accounts are provided and have sufficient lamports

### Debug Tips

- Always run with `--verbose` for detailed debugging information
- Verify program IDs match your compiled programs exactly
- Ensure account owners are set correctly in account JSON files
- Check that instruction data format matches the program's expectations

## Contributing

When contributing to this tool:

1. Follow existing Rust code patterns and naming conventions
2. Add comprehensive error handling for new features
3. Update examples when adding new functionality
4. Ensure all configuration validation is thorough
5. Add appropriate logging for debugging

## License

Part of the HawkFi SDK - see project root for license information.