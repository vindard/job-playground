default:
    @just --list

# Start postgres
up:
    docker compose up -d

# Stop postgres
down:
    docker compose down

# Run the hello world application
run:
    cargo run

# Build the application
build:
    cargo build

# Start postgres and run the application
start:
    docker compose up -d --wait
    cargo run

# Run retry/backoff demo - shows automatic retry with exponential backoff
retry:
    cargo run --bin retry_demo

# Run periodic heartbeat demo - shows self-rescheduling jobs
periodic:
    cargo run --bin periodic_demo

# Run unique job demo - shows singleton job pattern
unique:
    cargo run --bin unique_demo

# Run fan-out/chaining demo - shows jobs spawning other jobs
fanout:
    cargo run --bin fanout_demo

# Run scheduled future job demo - shows spawn_at for delayed execution
scheduled:
    cargo run --bin scheduled_demo

# Run stateful checkpoint demo - shows execution_state for progress tracking
stateful:
    cargo run --bin stateful_demo
