# Gaming Platform

An onchain prediction program where players bet on numbers and outcomes are determined by Switchboard's verifiable randomness (VRF).

## What I Built

This is a game where:

- Players pick a number (0-9) and place bets using SPL tokens (eg. USDC)
- Switchboard VRF generates truly random numbers
- Payouts are based on how close your guess is to the random number
- The house has a small edge to stay sustainable
- All game logic runs on onchain

## How It Works

1. **Admin initializes game** with token mint and game rules
2. **Admin funds house** with liquidity to pay winners
3. **Player places bet** - picks a number and amount
4. **Switchboard reveals random number** after a few seconds
5. **Anyone settles the bet** - calculates if player won
6. **Winner claims payout** automatically
7. **Bet account closes** - player gets rent back

## How to Test

### Clone the Repo

```bash
git clone https://github.com/donjne/game_program
cd game_program
```

### Build the Program

```bash
anchor build
```

### Deploy to Devnet

```bash
# Make sure you have devnet SOL before deploying
solana config set --url devnet

anchor deploy --provider.cluster devnet
```

### Test Directly on Devnet

```bash
anchor test --provider.cluster devnet
```

## Program Instructions

| Instruction | Description | Who Can Call |
|------------|-------------|--------------|
| `initialize_game` | Setup game config and house wallet | Admin |
| `fund_house` | Add liquidity to house | Admin |
| `withdraw_house_funds` | Withdraw profits | Admin |
| `place_bet` | Player places bet | Anyone |
| `settle_bet` | Resolve bet outcome | Anyone (permissionless) |
| `distribute_payout` | Send winnings to player | Winner only |
| `close_bet` | Close bet and reclaim rent | Player only |
| `update_game_config` | Modify game parameters | Admin |
| `toggle_game_status` | Pause/resume game | Admin |
| `cancel_bet` | Refund pending bet | Player only |

## Contributing

Feel free to open issues or submit PRs
