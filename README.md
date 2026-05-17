# Flux Task Runner

Declarative task runner with dependency management, written in Rust.

## Features

- **Declarative YAML config** - Define tasks in `flux.yaml`
- **Dependency management** - Automatic task ordering with `depends_on`
- **Parallel execution** - Run multiple tasks simultaneously
- **Watch mode** - Auto-run on file changes
- **Pre/Post hooks** - Execute commands before/after tasks
- **Multi-language support** - Works with cargo, npm, make, go, python
- **WebAssembly** - WASM target for edge runtimes
- **Docker support** - Containerized deployment

## Installation

### Native

```bash
# Clone
git clone https://github.com/yunusgungor/flux
cd flux

# Build
cargo build --release

# Install
sudo cp target/release/flux-core /usr/local/bin/flux
```

### Docker

```bash
# Build image
docker build -t flux-runner .

# Run
docker run --rm -v $(pwd):/workspace flux-runner help
```

### Docker Compose

```bash
# Using compose
docker-compose run --rm flux help
docker-compose run --rm flux-node build
docker-compose run --rm flux-rust test
```

## Usage

```bash
# Show help
flux help

# Run single task
flux build

# Run with dependencies (auto-resolved)
flux publish

# Parallel execution
flux build,test

# Watch mode
flux watch build .

# Dry run
flux publish --dry-run

# Dependency graph
flux graph
```

## Configuration

Create `flux.yaml` in your project root:

```yaml
build:
  command: "cargo build --release"
  description: "Release build"
  runner: "cargo"

test:
  command: "cargo test"
  description: "Run tests"
  runner: "cargo"
  depends_on: ["build"]

publish:
  command: "cargo publish"
  description: "Publish to crates.io"
  runner: "cargo"
  depends_on: ["test"]
  pre_hook: "echo 'Publishing...'"
  post_hook: "echo 'Published!'"
```

## Docker Examples

### Node.js Project
```bash
cd examples/node-project
docker run --rm -v $(pwd):/workspace flux-runner build
```

### Rust Project
```bash
cd examples/rust-project
docker run --rm -v $(pwd):/workspace flux-runner test
```

## Version History

| Version | Date | Feature |
|---------|------|---------|
| v0.0.4 | 2026-05-18 | Shell prototype |
| v0.1.0 | 2026-05-18 | Rust core |
| v0.2.0 | 2026-05-18 | Multi-language |
| v0.3.0 | 2026-05-18 | Parallel execution |
| v0.4.0 | 2026-05-18 | Dependencies + Hooks |
| v0.5.0 | 2026-05-18 | Watch mode |
| v0.5.1-wasm | 2026-05-18 | WebAssembly |
| v0.5.2 | 2026-05-18 | Docker deployment |

## License

MIT
