.PHONY: all run run-db run-ai build build-db build-ai clean test

all: run

# Run both services in parallel
run: build
	@echo "Starting both backend services (database-service and ai-service)..."
	@$(MAKE) -j 2 run-db run-ai

# Run the database-service (Axum API)
run-db:
	@echo "Starting database-service..."
	cd database-service && cargo run

# Run the ai-service (ZeroClaw AI Microservice)
run-ai:
	@echo "Starting ai-service..."
	cd ai-service && RUST_LOG=$${RUST_LOG:-zeroclaw_service=debug,tower_http=debug,info} cargo run

# Build both services
build: build-db build-ai

build-db:
	@echo "Building database-service..."
	cd database-service && cargo build

build-ai:
	@echo "Building ai-service..."
	cd ai-service && cargo build

# Clean compile artifacts
clean:
	@echo "Cleaning database-service..."
	cd database-service && cargo clean
	@echo "Cleaning ai-service..."
	cd ai-service && cargo clean

# Run tests for both services
test:
	@echo "Testing database-service..."
	cd database-service && cargo test
	@echo "Testing ai-service..."
	cd ai-service && cargo test
