#!/usr/bin/env bash
# --- coding: utf-8 -*-
#
# EMX Outline - Parser Build Script
#
# Automatically clones tree-sitter grammars and builds WASM parsers
#
# Usage:
#   ./scripts/build-parsers.sh fetch              # Fetch all parser sources
#   ./scripts/build-parsers.sh fetch markdown     # Fetch specific parser
#   ./scripts/build-parsers.sh build              # Build all fetched parsers
#   ./scripts/build-parsers.sh build markdown     # Build specific parser
#   ./scripts/build-parsers.sh clean              # Remove all fetched sources
#   ./scripts/build-parsers.sh                    # Fetch + Build (legacy mode)
#
# Prerequisites:
#   - tree-sitter CLI: cargo install tree-sitter-cli
#   - WASI SDK: https://wasi.dev/
#   - Rust wasm32-wasi target: rustup target add wasm32-wasi
#
# Windows WASI SDK location:
#   /opt/wasi-sdk/wasi-sdk-30.0-x86_64-windows/

set -e

# Configuration
BUILD_DIR="${BUILD_DIR:-build}"
OUTPUT_DIR="${OUTPUT_DIR:-parsers}"
VERBOSE="${VERBOSE:-false}"
WASI_SDK_PATH="${WASI_SDK_PATH:-/opt/wasi-sdk/wasi-sdk-30.0-x86_64-windows}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[1;32m'
YELLOW='\033[1;33m'
BLUE='\033[1;34m'
NC='\033[0m'

# Parser definitions:
# Format: "name|repo_url|extensions|>embedded_sub_parsers|@branch"
#
# - name: Language name (used as output directory)
# - repo_url: GitHub repository URL (same URL = shared clone)
# - extensions: Comma-separated file extensions
# - embedded_sub_parsers: ">" prefix = embedded parser for text blocks
# - branch: "@branch_name" suffix = checkout specific branch (default: main branch)
#
# Examples:
#   "python|https://github.com/tree-sitter/tree-sitter-python|.py|"           # Simple
#   "markdown|https://github.com/tree-sitter-grammars/tree-sitter-markdown|.md|>inline"  # With embedded
#   "typescript|https://github.com/tree-sitter/tree-sitter-typescript|.ts|"   # Multi-lang repo
#   "tsx|https://github.com/tree-sitter/tree-sitter-typescript|.tsx|"         # Shares clone with typescript
#   "sql|https://github.com/DerekStride/tree-sitter-sql|.sql||@gh-pages"      # Specific branch

declare -a PARSERS

PARSERS=(
    # P0 - Core Languages
    "markdown|https://github.com/tree-sitter-grammars/tree-sitter-markdown|.md,.markdown|>inline"
    "javascript|https://github.com/tree-sitter/tree-sitter-javascript|.js,.jsx|"
    "typescript|https://github.com/tree-sitter/tree-sitter-typescript|.ts|"
    "tsx|https://github.com/tree-sitter/tree-sitter-typescript|.tsx|"
    "python|https://github.com/tree-sitter/tree-sitter-python|.py,.py3,.pyw|"
    "json|https://github.com/tree-sitter/tree-sitter-json|.json|"

    # P1 - Mainstream Languages
    "go|https://github.com/tree-sitter/tree-sitter-go|.go|"
    "rust|https://github.com/tree-sitter/tree-sitter-rust|.rs|"
    "java|https://github.com/tree-sitter/tree-sitter-java|.java|"
    "c|https://github.com/tree-sitter/tree-sitter-c|.c,.h|"
    "cpp|https://github.com/tree-sitter/tree-sitter-cpp|.cpp,.cc,.cxx,.hpp,.hxx,.hh,.cu,.cuh|"
    "csharp|https://github.com/tree-sitter/tree-sitter-c-sharp|.cs|"
    "html|https://github.com/tree-sitter/tree-sitter-html|.html,.htm|"
    "css|https://github.com/tree-sitter/tree-sitter-css|.css,.scss|"

    # P2 - Common Languages
    "ruby|https://github.com/tree-sitter/tree-sitter-ruby|.rb,.rake|"
    "php|https://github.com/tree-sitter/tree-sitter-php|.php,.phtml|"
    "swift|https://github.com/tree-sitter/tree-sitter-swift|.swift|"
    "kotlin|https://github.com/tree-sitter-grammars/tree-sitter-kotlin|.kt,.kts|"
    "scala|https://github.com/tree-sitter/tree-sitter-scala|.scala,.sc|"
    "yaml|https://github.com/tree-sitter-grammars/tree-sitter-yaml|.yaml,.yml|"

    # P3 - Additional Languages
    "bash|https://github.com/tree-sitter/tree-sitter-bash|.sh,.bash,.zsh|"
    "sql|https://github.com/DerekStride/tree-sitter-sql|.sql||@gh-pages"
    "lua|https://github.com/tree-sitter-grammars/tree-sitter-lua|.lua|"
    "toml|https://github.com/tree-sitter-grammars/tree-sitter-toml|.toml|"
    "hcl|https://github.com/tree-sitter-grammars/tree-sitter-hcl|.tf,.hcl|"

    # Multi-parser repos (independent languages sharing same repo)
    "ocaml|https://github.com/tree-sitter/tree-sitter-ocaml|.ml|"
    "ocaml_interface|https://github.com/tree-sitter/tree-sitter-ocaml|.mli|"

    # Other Languages
    "elixir|https://github.com/elixir-lang/tree-sitter-elixir|.ex,.exs|"
    "dockerfile|https://github.com/camdencheek/tree-sitter-dockerfile|Dockerfile,dockerfile|"
    "make|https://github.com/tree-sitter-grammars/tree-sitter-make|Makefile,makefile,mk|"
    "cmake|https://github.com/uyha/tree-sitter-cmake|.cmake|"
    "graphql|https://github.com/dralletje/tree-sitter-graphql|.graphql,.gql|"
    "protobuf|https://github.com/coder3101/tree-sitter-proto|.proto|"
    "regex|https://github.com/tree-sitter/tree-sitter-regex|.regex|"
    "svelte|https://github.com/tree-sitter-grammars/tree-sitter-svelte|.svelte|"
    "vue|https://github.com/tree-sitter-grammars/tree-sitter-vue|.vue|"
    "nix|https://github.com/nix-community/tree-sitter-nix|.nix|"
    "solidity|https://github.com/JoranHonig/tree-sitter-solidity|.sol|"
    "elm|https://github.com/elm-tooling/tree-sitter-elm|.elm|"
    "zig|https://github.com/tree-sitter-grammars/tree-sitter-zig|.zig|"
    "groovy|https://github.com/murtaza64/tree-sitter-groovy|.groovy,.gradle|"
)

# Track cloned repos to avoid duplicate clones
declare -A CLONED_REPOS

# Helper functions (output to stderr to avoid capture)
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1" >&2
}

log_success() {
    echo -e "${GREEN}[OK]${NC} $1" >&2
}

log_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1" >&2
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1" >&2
}

# Get unique clone directory for a repo URL
get_clone_dir() {
    local repo_url=$1
    # Extract repo name from URL
    local repo_name=$(basename "$repo_url" | sed 's/.git$//')
    echo "$BUILD_DIR/$repo_name"
}

# Fetch (clone) a repository without building
# Idempotent: can be called multiple times, skips existing repos
# Arguments: repo_url [branch]
#   branch: optional, format "@branch_name"
fetch_repo() {
    local repo_url=$1
    local branch=$2
    local clone_dir=$(get_clone_dir "$repo_url")

    # Check if already fetched in this session
    if [ -n "${CLONED_REPOS[$repo_url]}" ]; then
        log_info "Already fetched: $clone_dir"
        return 0
    fi

    # Check if repo already exists
    if [ -d "$clone_dir/.git" ]; then
        log_success "Exists: $clone_dir"
        CLONED_REPOS[$repo_url]="$clone_dir"
        return 0
    fi

    # Determine clone command based on branch
    local branch_arg=""
    if [ -n "$branch" ]; then
        # Remove @ prefix
        branch="${branch#@}"
        branch_arg="-b $branch"
        log_info "Cloning $repo_url (branch: $branch) to $clone_dir"
    else
        log_info "Cloning $repo_url to $clone_dir"
    fi

    # Clone new repository
    git clone --depth 1 $branch_arg "$repo_url" "$clone_dir" || {
        log_error "Failed to clone $repo_url"
        return 1
    }

    CLONED_REPOS[$repo_url]="$clone_dir"
    log_success "Fetched: $clone_dir"
    return 0
}

# Ensure repo exists (for build phase)
ensure_repo() {
    local repo_url=$1
    local clone_dir=$(get_clone_dir "$repo_url")

    if [ -n "${CLONED_REPOS[$repo_url]}" ]; then
        return 0
    fi

    if [ -d "$clone_dir/.git" ]; then
        CLONED_REPOS[$repo_url]="$clone_dir"
        return 0
    fi

    log_error "Repository not fetched: $clone_dir"
    log_error "Run 'fetch' command first"
    return 1
}

# Find grammar directory (some repos have grammar.js in subdirectories)
find_grammar_dir() {
    local base_dir=$1
    local name=$2

    # Check for grammar.js in base directory
    if [ -f "$base_dir/grammar.js" ]; then
        echo "$base_dir"
        return 0
    fi

    # Check for grammars/<name>/grammar.js pattern (e.g., ocaml repo)
    local sub_dir="$base_dir/grammars/$name"
    if [ -f "$sub_dir/grammar.js" ]; then
        echo "$sub_dir"
        return 0
    fi

    # Check for tree-sitter-<name>/grammar.js pattern (e.g., markdown)
    sub_dir="$base_dir/tree-sitter-$name"
    if [ -f "$sub_dir/grammar.js" ]; then
        echo "$sub_dir"
        return 0
    fi

    # Check for <name>/grammar.js pattern
    sub_dir="$base_dir/$name"
    if [ -f "$sub_dir/grammar.js" ]; then
        echo "$sub_dir"
        return 0
    fi

    # Fallback: search for any grammar.js
    local found=$(find "$base_dir" -name "grammar.js" -type f | head -1)
    if [ -n "$found" ]; then
        dirname "$found"
        return 0
    fi

    echo "$base_dir"
    return 0
}

# Build WASM parser
build_wasm() {
    local base_dir=$1
    local name=$2

    # Find the actual grammar directory
    local grammar_dir
    grammar_dir=$(find_grammar_dir "$base_dir" "$name")

    log_info "Building WASM for $name in $grammar_dir"

    # Set WASI SDK environment if available
    if [ -d "$WASI_SDK_PATH" ]; then
        export WASI_SDK_PATH="$WASI_SDK_PATH"
        log_info "Using WASI SDK: $WASI_SDK_PATH"
    fi

    # Run tree-sitter build
    (cd "$grammar_dir" && tree-sitter build --wasm) || {
        log_error "tree-sitter build --wasm failed for $name"
        return 1
    }

    # Find the generated WASM file
    local wasm_file=""
    for f in "$grammar_dir"/*.wasm; do
        if [ -f "$f" ]; then
            wasm_file="$f"
            break
        fi
    done

    if [ -z "$wasm_file" ]; then
        # Also check subdirectories
        wasm_file=$(find "$grammar_dir" -name "*.wasm" -type f | head -1)
    fi

    if [ -z "$wasm_file" ]; then
        log_error "No WASM file generated for $name"
        return 1
    fi

    echo "$wasm_file"
    return 0
}

# Build embedded sub-parser (e.g., markdown inline)
build_embedded_parser() {
    local clone_dir=$1
    local name=$2
    local embedded=$3

    log_info "Building embedded parser '$embedded' for $name"

    # Convert underscores to hyphens for directory matching
    local embedded_hyphen=$(echo "$embedded" | tr '_' '-')

    # Common embedded parser directory patterns
    local sub_dirs=(
        "$clone_dir/tree-sitter-$name-$embedded_hyphen"   # tree-sitter-markdown-inline
        "$clone_dir/$embedded"                            # inline/
        "$clone_dir/grammars/$embedded_hyphen"            # grammars/inline
    )

    local sub_dir=""
    for dir in "${sub_dirs[@]}"; do
        if [ -d "$dir" ] && [ -f "$dir/grammar.js" ]; then
            sub_dir="$dir"
            break
        fi
    done

    # Fallback: search for grammar.js with embedded name in path
    if [ -z "$sub_dir" ]; then
        local found=$(find "$clone_dir" -path "*$embedded_hyphen*" -name "grammar.js" -type f | head -1)
        if [ -n "$found" ]; then
            sub_dir=$(dirname "$found")
        fi
    fi

    if [ -z "$sub_dir" ]; then
        log_error "Embedded parser directory not found for '$embedded' in $clone_dir"
        return 1
    fi

    log_info "Embedded parser directory: $sub_dir"

    # Set WASI SDK environment if available
    if [ -d "$WASI_SDK_PATH" ]; then
        export WASI_SDK_PATH="$WASI_SDK_PATH"
    fi

    (cd "$sub_dir" && tree-sitter build --wasm) || {
        log_error "tree-sitter build --wasm failed for embedded parser '$embedded'"
        return 1
    }

    # Find generated WASM file
    local wasm_file=""
    for f in "$sub_dir"/*.wasm; do
        if [ -f "$f" ]; then
            wasm_file="$f"
            break
        fi
    done

    if [ -z "$wasm_file" ]; then
        wasm_file=$(find "$sub_dir" -name "*.wasm" -type f | head -1)
    fi

    if [ -z "$wasm_file" ]; then
        log_error "No WASM file generated for embedded parser '$embedded'"
        return 1
    fi

    echo "$wasm_file"
    return 0
}

# Create extension registration files (for language detection)
create_extension_files() {
    local name=$1
    local extensions=$2

    # Replace commas with spaces for iteration
    local ext_list=$(echo "$extensions" | tr ',' ' ')

    for ext in $ext_list; do
        local ext_file="$OUTPUT_DIR/$name$ext"
        if [ ! -f "$ext_file" ]; then
            touch "$ext_file"
            log_info "Created extension marker: $ext_file"
        fi
    done
}

# Build a single parser (requires repo to be fetched first)
build_parser() {
    local name=$1
    local repo_url=$2
    local extensions=$3
    local embedded_parsers=$4

    local clone_dir=$(get_clone_dir "$repo_url")
    local output_dir="$OUTPUT_DIR/$name"

    echo ""
    echo -e "${BLUE}========================================${NC}"
    echo -e "${BLUE}Building parser: $name${NC}"
    echo -e "${BLUE}========================================${NC}"

    # Step 1: Ensure repository exists (must be fetched first)
    ensure_repo "$repo_url" || return 1

    # Step 2: Build main parser
    local wasm_file
    wasm_file=$(build_wasm "$clone_dir" "$name") || return 1

    # Create output directory
    mkdir -p "$output_dir"

    # Copy main parser
    cp "$wasm_file" "$output_dir/parser.wasm"
    log_success "Main parser: $output_dir/parser.wasm"

    # Step 3: Build embedded parsers (if any, marked with >)
    if [ -n "$embedded_parsers" ]; then
        # Remove > prefix and split by comma
        local embedded_list=$(echo "$embedded_parsers" | sed 's/^>//' | tr ',' ' ')
        for embedded in $embedded_list; do
            local embedded_wasm_file
            embedded_wasm_file=$(build_embedded_parser "$clone_dir" "$name" "$embedded") || {
                log_warning "Embedded parser '$embedded' failed, continuing..."
                continue
            }

            local embedded_output="$output_dir/${embedded}_parser.wasm"
            cp "$embedded_wasm_file" "$embedded_output"
            log_success "Embedded parser: $embedded_output"
        done
    fi

    # Step 4: Create extension registration files
    create_extension_files "$name" "$extensions"

    log_success "Completed: $name parser"
    return 0
}

# Fetch a single parser's repository
fetch_parser() {
    local name=$1
    local repo_url=$2
    local branch=$3

    echo ""
    log_info "Fetching: $name"
    fetch_repo "$repo_url" "$branch" || return 1
    return 0
}

# Clean all fetched parser sources
clean_parsers() {
    log_info "Cleaning build directory: $BUILD_DIR"

    if [ -d "$BUILD_DIR" ]; then
        rm -rf "$BUILD_DIR"
        log_success "Cleaned: $BUILD_DIR"
    else
        log_info "Build directory does not exist: $BUILD_DIR"
    fi

    # Clear the tracking array
    CLONED_REPOS=()
}

# Show available parsers
list_parsers() {
    echo "Available parsers:"
    echo ""
    printf "  %-20s %-30s %s\n" "NAME" "EXTENSIONS" "EMBEDDED"
    echo "  ------------------------------------------------------------------------"
    for parser_def in "${PARSERS[@]}"; do
        IFS='|' read -r name repo extensions embedded <<< "$parser_def"
        printf "  %-20s %-30s %s\n" "$name" "$extensions" "$embedded"
    done
}

# Main function
main() {
    local command=""
    local languages=()

    # Parse command first
    if [[ $# -gt 0 ]] && [[ ! "$1" =~ ^- ]]; then
        case "$1" in
            fetch|build|clean)
                command="$1"
                shift
                ;;
        esac
    fi

    while [[ $# -gt 0 ]]; do
        case "$1" in
            -l|--languages)
                shift
                if [ -n "$1" ]; then
                    IFS=',' read -ra languages <<< "$1"
                fi
                ;;
            -b|--build-dir)
                shift
                BUILD_DIR="$1"
                ;;
            -o|--output-dir)
                shift
                OUTPUT_DIR="$1"
                ;;
            -w|--wasi-sdk)
                shift
                WASI_SDK_PATH="$1"
                ;;
            -v|--verbose)
                VERBOSE="true"
                ;;
            --list)
                list_parsers
                exit 0
                ;;
            -h|--help)
                show_help
                exit 0
                ;;
            -*)
                log_error "Unknown option: $1"
                exit 1
                ;;
            *)
                # Positional argument - language name
                languages+=("$1")
                ;;
        esac
        shift
    done

    # Create directories
    mkdir -p "$BUILD_DIR"
    mkdir -p "$OUTPUT_DIR"

    echo -e "${GREEN}EMX Outline Parser Builder${NC}"
    echo "Command: ${command:-all (fetch+build)}"
    echo "Build directory: $BUILD_DIR"
    echo "Output directory: $OUTPUT_DIR"
    if [ "$command" != "fetch" ]; then
        echo "WASI SDK: $WASI_SDK_PATH"
    fi
    echo ""

    # Handle commands
    case "$command" in
        clean)
            clean_parsers
            exit 0
            ;;
        fetch)
            run_fetch "${languages[@]}"
            ;;
        build)
            run_build "${languages[@]}"
            ;;
        "")
            # Legacy mode: fetch + build
            run_fetch "${languages[@]}" && run_build "${languages[@]}"
            ;;
    esac
}

show_help() {
    echo "EMX Outline Parser Builder"
    echo ""
    echo "Usage: $0 <command> [options] [languages...]"
    echo ""
    echo "Commands:"
    echo "  fetch     Clone parser repositories (idempotent, skips existing)"
    echo "  build     Build WASM parsers from fetched repositories"
    echo "  clean     Remove all fetched parser sources"
    echo "  (none)    Fetch + Build (legacy mode)"
    echo ""
    echo "Options:"
    echo "  -l, --languages <list>   Comma-separated list of languages"
    echo "  -b, --build-dir <dir>    Build directory (default: build)"
    echo "  -o, --output-dir <dir>   Output directory (default: parsers)"
    echo "  -w, --wasi-sdk <path>    WASI SDK path"
    echo "  -v, --verbose            Verbose output"
    echo "  --list                   List available parsers"
    echo "  -h, --help               Show this help"
    echo ""
    echo "Examples:"
    echo "  $0 fetch                       # Fetch all parser sources"
    echo "  $0 fetch markdown python       # Fetch specific parsers"
    echo "  $0 build                       # Build all fetched parsers"
    echo "  $0 build markdown              # Build specific parser"
    echo "  $0 clean                       # Remove all fetched sources"
    echo "  $0                             # Fetch + Build all"
    echo "  $0 -l python,javascript        # Fetch + Build specific parsers"
    echo ""
    echo "Note: Parsers with same repo URL share a single clone."
    echo ""
    list_parsers
}

# Run fetch phase
run_fetch() {
    local languages=("$@")
    local fetched=()
    local failed=()
    local skipped=()

    echo -e "${BLUE}=== Fetch Phase ===${NC}"
    echo ""

    for parser_def in "${PARSERS[@]}"; do
        # Parse 5 fields: name|repo|extensions|embedded|branch
        IFS='|' read -r name repo extensions embedded branch <<< "$parser_def"

        # Check if this language should be fetched
        if [ ${#languages[@]} -gt 0 ]; then
            local should_process=false
            for lang in "${languages[@]}"; do
                if [ "$lang" = "$name" ]; then
                    should_process=true
                    break
                fi
            done
            if [ "$should_process" = false ]; then
                continue
            fi
        fi

        local clone_dir=$(get_clone_dir "$repo")

        if [ -d "$clone_dir/.git" ]; then
            skipped+=("$name")
            CLONED_REPOS[$repo]="$clone_dir"
        elif fetch_parser "$name" "$repo" "$branch"; then
            fetched+=("$name")
        else
            failed+=("$name")
        fi
    done

    # Summary
    echo ""
    echo -e "${BLUE}========================================${NC}"
    echo -e "${BLUE}Fetch Summary${NC}"
    echo -e "${BLUE}========================================${NC}"

    if [ ${#fetched[@]} -gt 0 ]; then
        echo -e "${GREEN}Fetched ${#fetched[@]} parser(s):${NC} ${fetched[*]}"
    fi

    if [ ${#skipped[@]} -gt 0 ]; then
        echo -e "${YELLOW}Skipped ${#skipped[@]} existing:${NC} ${skipped[*]}"
    fi

    if [ ${#failed[@]} -gt 0 ]; then
        echo -e "${RED}Failed ${#failed[@]} parser(s):${NC} ${failed[*]}"
        return 1
    fi

    if [ ${#fetched[@]} -eq 0 ] && [ ${#skipped[@]} -eq 0 ] && [ ${#failed[@]} -eq 0 ]; then
        echo "No parsers matched. Use --list to see available parsers."
    fi

    return 0
}

# Run build phase
run_build() {
    local languages=("$@")
    local built=()
    local failed=()
    local missing=()

    echo -e "${BLUE}=== Build Phase ===${NC}"

    for parser_def in "${PARSERS[@]}"; do
        IFS='|' read -r name repo extensions embedded <<< "$parser_def"

        # Check if this language should be built
        if [ ${#languages[@]} -gt 0 ]; then
            local should_build=false
            for lang in "${languages[@]}"; do
                if [ "$lang" = "$name" ]; then
                    should_build=true
                    break
                fi
            done
            if [ "$should_build" = false ]; then
                continue
            fi
        fi

        # Check if repo is fetched
        local clone_dir=$(get_clone_dir "$repo")
        if [ ! -d "$clone_dir/.git" ]; then
            missing+=("$name")
            log_warning "Not fetched: $name (run 'fetch' first)"
            continue
        fi

        if build_parser "$name" "$repo" "$extensions" "$embedded"; then
            built+=("$name")
        else
            failed+=("$name")
        fi
    done

    # Summary
    echo ""
    echo -e "${BLUE}========================================${NC}"
    echo -e "${BLUE}Build Summary${NC}"
    echo -e "${BLUE}========================================${NC}"

    if [ ${#built[@]} -gt 0 ]; then
        echo -e "${GREEN}Built ${#built[@]} parser(s):${NC} ${built[*]}"
    fi

    if [ ${#missing[@]} -gt 0 ]; then
        echo -e "${YELLOW}Missing ${#missing[@]} parser(s):${NC} ${missing[*]}"
    fi

    if [ ${#failed[@]} -gt 0 ]; then
        echo -e "${RED}Failed ${#failed[@]} parser(s):${NC} ${failed[*]}"
        return 1
    fi

    if [ ${#built[@]} -eq 0 ] && [ ${#failed[@]} -eq 0 ] && [ ${#missing[@]} -eq 0 ]; then
        echo "No parsers built. Use --list to see available parsers."
    fi

    return 0
}

main "$@"
