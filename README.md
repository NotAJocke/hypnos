# Hypnos

A sleep cycle calculator that helps you find optimal wake and bed times based on 90-minute sleep cycles.

## Installation

```bash
cargo install --path .
```

## Usage

### Interactive TUI (default)

```bash
hypnos
```

### Calculate wake times if sleeping now

```bash
hypnos now
```

### Calculate bedtimes for a specific wake time

```bash
hypnos wake 07:30
```

### Options

- `-s, --sleep-delay <MINUTES>`: Time to fall asleep (default: 15 minutes)

## Features

- **Sleep Now**: Calculate optimal wake times based on when you'll fall asleep
- **Wake At**: Calculate optimal bedtimes based on when you need to wake up
- **Interactive TUI**: Terminal-based UI with real-time updates
- **Sleep cycles**: Uses 90-minute sleep cycle algorithm (4-6 cycles recommended)
- **Recommendation**: Highlights optimal 5-6 cycle options

## How It Works

Hypnos uses the 90-minute sleep cycle methodology:
- Each sleep cycle is 90 minutes
- 4-6 cycles (6-9 hours) is recommended for most adults
- The recommended times (5-6 cycles) are marked with ⭐