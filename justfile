default:
    @just --list

# Start postgres
up:
    docker compose up -d

# Stop postgres
down:
    docker compose down

# Run the application
run:
    cargo run

# Build the application
build:
    cargo build

# Start postgres and run the application
start:
    docker compose up -d --wait
    cargo run
