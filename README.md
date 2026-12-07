# Mizan

[Download Mizan for Windows](https://github.com/CipherVaults/Mizan/releases/latest)

Mizan is a local-first personal finance app for 64-bit Windows. Track accounts and spending, review budgets, build reports, and plan ahead from your own ledger.

## Install and get started

1. Run **Mizan-Setup.exe**. Setup adds desktop and Start menu shortcuts for the current user.
2. Explore the sample ledger, then choose **Open my ledger** to start your own.
3. Select **New entry** to log income, expenses, or transfers.
4. Open **Settings → Data and backups** to save an encrypted copy of your ledger.

Press **Ctrl+F** to search the Activity table in place or find an entry from another screen. Activity offers **Undo** after editing or deleting an entry. Windows stores your ledger in `%LOCALAPPDATA%\Mizan` so it stays available when the app is upgraded. **Settings → Check for updates** opens the official releases page.

## Accounts and entries

- **Activity** supports split purchases, linked refunds, notes, projects, favorites, and CSV export.
- **Accounts** tracks cash, checking, savings, credit cards, and loans. Transfers and credit card payments move money between accounts, and card purchases are counted as expenses when recorded.
- **Plan** tracks bills, subscriptions, expected paychecks, budgets, and savings goals. Confirm a recurring item when the money moves. A savings contribution earmarks money. Record a transfer separately if you move it between accounts.
- **Settings → Categories** lets you add, rename, reorder, or archive the starter categories.

New ledgers use **EGP**. Choose **EGP** or **USD** per entry. A foreign-currency entry keeps its original amount and uses the exchange rate you enter for balances and reports.

## Report Builder

Build a report with the chart, measure, rows, and columns you choose. Filter by date, account, category, project, entry type, or original currency. **Budget vs Actual** includes monthly category pivots for planned spending, actual spending, and the difference. In **Spending**, choose donut, bars, or table with your current filters in place.

- A **Calculated measure** can be a sum, difference, percentage, or trailing three months. Saved measures are available when editing report tiles. Percentages appear when their denominator is nonzero.
- **View entries** opens the transactions behind a number. **Open in Activity** continues with those transactions selected.
- **Copy link** saves a local report or entry link. Paste it into **Settings → Open link** on the same Windows installation. The link contains an identifier for the saved view or entry.
- **Export filtered CSV** exports transactions from the current report selection.

## Statements and planning

- **Import a statement** from a UTF-8 CSV file or an Excel `.xlsx` worksheet. Map the date, description, and signed amount columns, then review duplicate and transfer matches. Save a profile to reuse the mapping when another statement has the same headers.
- **Planning workspace** compares saved scenarios with a 90-day baseline forecast, including each scenario’s lowest balance, date, and ending balance.
- **Savings goal seek** calculates the equal monthly contribution needed for a target based on what you have saved and the time you have left. The calculation assumes no interest.
- Record assets and debt payments, reconcile statements, or save a month-close snapshot to export as PDF or Excel.

## Data and backups

**Settings → App lock** lets you set a password for startup and use **Lock now** during a session. The lock protects the app window. The SQLite ledger is plaintext on-device and access follows Windows file permissions.

Use a password-encrypted backup to move your ledger to another computer. **Restore backup** replaces the ledger. **Merge backup** lets you review additions and resolve conflicts. Keep the backup password separately. Windows can also restore compatible backups exported from previous Mizan releases.

## Development

Install the pinned Rust toolchain and a Windows MSVC build tools installation. Run these commands from the repository root.

```powershell
cargo test --locked --workspace
cargo run --locked -p mizan
```

Build the release binary with `cargo build --release --locked -p mizan`. Run NSIS with `packaging/installer.nsi` from the packaging directory to build the installer. Windows CI tests installation, shortcut creation, ledger retention on upgrade, and startup of the installed app.

## Credits

Published by **CipherVaults**.

Credits to **Mohamed Sayed**.
