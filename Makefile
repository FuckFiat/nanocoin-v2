# NanoCoin v2.0 Build System

.PHONY: all blockchain miner clean

all: blockchain miner

blockchain:
	@echo "🖤 Building NanoCoin Blockchain (Rust)..."
	cd blockchain && cargo build --release
	@echo "✅ Blockchain built: target/release/nanocoind"

miner:
	@echo "⛏️ Building NanoHash-X CUDA Miner..."
	cd cuda-miner && mkdir -p build && cd build && \
		nvcc -O3 -arch=sm_80 -o nanominer ../src/nanohash.cu -lcuda -lcudart
	@echo "✅ Miner built: cuda-miner/build/nanominer"

pool:
	@echo "🌐 Building Mining Pool (Go)..."
	cd pool && go build -o pool main.go
	@echo "✅ Pool built: pool/pool"

wallet:
	@echo "💰 Building GUI Wallet..."
	cd wallet && npm install && npm run build
	@echo "✅ Wallet built"

run-blockchain:
	./blockchain/target/release/nanocoind

run-miner:
	./cuda-miner/build/nanominer

clean:
	cd blockchain && cargo clean
	rm -rf cuda-miner/build
	rm -rf wallet/build

install-deps:
	@echo "Installing dependencies..."
	rustup update
	rustup target add x86_64-unknown-linux-gnu
	@echo "✅ Dependencies installed"
