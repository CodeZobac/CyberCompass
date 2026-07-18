# Suggested Commands

Command list for setting up, running, and developing Cyber Compass.

## Docker Orchestration (Makefile)
These commands are designed for running services on a Linux host (with GPU support if available).

- **Setup Docker**:
  ```bash
  make setup_docker
  ```
  Installs Docker and Docker Compose Plugin. Requires a log out/in cycle.

- **Setup GPU Acceleration**:
  ```bash
  make setup_nvidia
  ```
  Installs the NVIDIA Container Toolkit and configures Docker to use NVIDIA runtimes.

- **Build Services**:
  ```bash
  make build
  ```
  Builds the Next.js web application and fetches container resources.

- **Start Stack**:
  ```bash
  make start
  ```
  Starts all containers, runs `./create-model.sh` to initialize the Ollama model, and prints application URLs.

- **Logs Monitoring**:
  ```bash
  make logs
  ```
  Follows container logs across all docker services.

- **Clean Stack**:
  ```bash
  make clean
  ```
  Shuts down containers and destroys Docker volumes (database state, cached models).

## Local Development (Outside Docker)

### Frontend (`/app`)
- **Install Dependencies**:
  ```bash
  npm install
  ```
- **Run Dev Server**:
  ```bash
  npm run dev
  ```
  Launches the Next.js application at http://localhost:3000.
- **Code Quality Checks**:
  ```bash
  npm run lint
  ```

### Database Service (`/backend/database-service`)
- **Check Compilation**:
  ```bash
  cargo check
  ```
- **Run Migrations**:
  ```bash
  cargo sqlx migrate run
  ```
- **Generate Offline SQLx Cache**:
  ```bash
  cargo sqlx prepare
  ```
- **Run Backend API**:
  ```bash
  cargo run
  ```

### AI Microservice (`/backend/ai-service`)
- **Check Compilation**:
  ```bash
  cargo check
  ```
- **Run AI WebSocket Service**:
  ```bash
  cargo run
  ```
