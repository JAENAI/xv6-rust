RUSTC ?= rustc
CC ?= gcc

BUILD_DIR := build
RUSTFLAGS ?= --edition 2021

.PHONY: all test test-rust test-asm rust-bootmain rust-elf rust-x86 asm-bootasm asm-entry clean

all: test

test:
	@$(MAKE) -k test-rust test-asm

test-rust: rust-bootmain rust-elf rust-x86

rust-bootmain:
	@mkdir -p $(BUILD_DIR)
	$(RUSTC) $(RUSTFLAGS) --crate-type lib --emit metadata bootmain.rs \
		-o $(BUILD_DIR)/bootmain.rmeta

rust-elf:
	@mkdir -p $(BUILD_DIR)
	$(RUSTC) $(RUSTFLAGS) --crate-type lib --emit metadata elf.rs \
		-o $(BUILD_DIR)/elf.rmeta

rust-x86:
	@mkdir -p $(BUILD_DIR)
	$(RUSTC) $(RUSTFLAGS) --crate-type lib --emit metadata x86.rs \
		-o $(BUILD_DIR)/x86.rmeta

test-asm: asm-bootasm asm-entry

asm-bootasm:
	@mkdir -p $(BUILD_DIR)
	$(CC) -m32 -c bootasm.S -o $(BUILD_DIR)/bootasm.o

asm-entry:
	@mkdir -p $(BUILD_DIR)
	$(CC) -m32 -c entry.S -o $(BUILD_DIR)/entry.o

clean:
	rm -rf $(BUILD_DIR)
