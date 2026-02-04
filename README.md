# Log Analyzer
Simple CLI application for analyzing Minecraft server logs

I wrote this program to learn more about rust

Most of the logic is just a rewrite of the [kotlin Log Analyzer](https://github.com/AdamBurdik/LogAnalyzer/tree/master)

# How to build
1. Clone the repository
```bash
   git clone https://github.com/AdamBurdik/LogAnalyzer.rs
```
2. Navigate to the directory
```bash
   cd LogAnalyzer.rs
```
Build the project using cargo
```shell
cargo build --release
```

# How to use
```shell
./LogAnalyzer <file> [options]
```

You can print help menu using --help option
```shell
./LogAnalyzer --help
```

These are possible options:
```shell
-c, --colored          Print log entries with colors
    --level <LEVEL>    Show only specific entry level [possible values: info, warn, error]
    --search <SEARCH>  Search log by text occurrence
    --regex <REGEX>    Regex filter
    --head <HEAD>      Show first N entries
    --tail <TAIL>      Show last N entries
    --interactive      Step through output
-h, --help             Print help
-V, --version          Print version
```

You can test the application on provided example log `example.log`

Options can be nested
```shell
./LogAnalyzer example.log --level info --colored --i --regex "(\S+) joined the game"
```

# Requirements
- Cargo & Rust