# make SPRONG=<folder>   build/prybar-motion, from a checkout of sprongmotion-runtime (see README.md)
# make install BIN=<folder of prybar>
# Windows: the same with MinGW-w64, CC=x86_64-w64-mingw32-gcc from another system
CC     ?= cc
CFLAGS ?= -O2
SPRONG ?= sprongmotion-runtime
MACHINE := $(shell $(CC) -dumpmachine)
WINDOWS = $(findstring mingw,$(MACHINE))
OUT     = build/prybar-motion$(if $(WINDOWS),.exe,)
# No contracted maths: one prompt and seed give the same clip on every system.
FLAGS   = -std=c11 -Wall -Wextra -ffp-contract=off -I$(SPRONG)/include
LIBS    = -lm $(if $(WINDOWS),-static -lshell32,-pthread)

$(OUT): main.c $(wildcard $(SPRONG)/src/*.c) $(SPRONG)/include/sprongmotion.h
	mkdir -p build
	$(CC) $(FLAGS) $(CFLAGS) main.c $(wildcard $(SPRONG)/src/*.c) -o $@ $(LIBS)

install: $(OUT)
	cp $(OUT) $(BIN)/
clean:
	rm -rf build
.PHONY: install clean
