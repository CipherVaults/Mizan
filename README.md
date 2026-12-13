# Mizan

[Download Mizan for Windows](https://github.com/CipherVaults/Mizan/releases/latest) · [Version 1.4.0 release notes](https://github.com/CipherVaults/Mizan/releases/tag/v1.4.0)

Mizan is a local-first personal finance app for 64-bit Windows. Track accounts and spending, review budgets, build reports, and plan ahead from your own ledger.

![Mizan Home on Windows showing sample income, spending, cash flow, recent activity, and account balances](docs/screenshots/windows-home.png)

Screenshots use Mizan’s built-in sample ledger.

## What’s new in 1.4.0

- Refined desktop layouts across **Home**, **Activity**, **Accounts**, **Plan**, **Reports**, **Planning workspace**, and **Settings**, with Source Sans 3 typography and the blue-and-white scales icon across the Windows app and installer.
- Crisp in-app icons and charts at 100%, 125%, and 150% Windows display scaling, plus comfortable default and minimum window sizing for scaled displays.
- Full keyboard navigation (**Tab** / **Shift+Tab**, **Enter** / **Ctrl+Enter**, **Escape**), modal focus isolation, sticky dialog headers and action bars, and clear inline validation.
- Direct **Spending** chart drill-through, cleaner refund, transfer, and split entry details, visible **Entry type** filtering and USD subtitles in **Activity**, accurate **Debt by account** reporting, and cleaner handling of long labels and large amounts.

## What’s new in 1.3.0

- Hover over a slice or bar in **Reports → Spending** to see its category and amount. The matching chart mark highlights as you move between categories.
- Spending charts draw every slice and bar, with matching color swatches in the breakdown.
- The Windows download includes a separate `Mizan-Setup.exe.sha256` file for verifying the installer.

## What’s new in 1.2.0

- A redesigned Windows workspace with contextual search, a side panel for entries, and Undo after edits and deletes.
- Interactive report slicers, labeled charts, monthly budget pivots, reusable measures, and links to filtered reports and entries.
- Excel statement import with reusable column mappings, cash forecast scenarios, and a savings goal calculator.
- A password option for app startup and a **Lock now** control.

## Install and get started

1. Run **Mizan-Setup.exe**. Setup adds desktop and Start menu shortcuts for the current user.
2. Explore the sample ledger, then choose **Open my ledger** to start your own.
3. Select **New entry** to log income, expenses, or transfers.
4. Open **Settings → Data and backups** to save an encrypted copy of your ledger.

Press **Ctrl+F** on **Activity** to search its table in place. From another screen, it opens global entry search. After editing or deleting an entry, select **Undo** to restore it and highlight the affected row. Windows stores your ledger in `%LOCALAPPDATA%\Mizan` so it stays available when the app is upgraded. **Settings → Check for updates** opens the official releases page.

## Accounts and entries

- **Activity** supports split purchases, linked refunds, notes, projects, favorites, and CSV export.
- **Accounts** tracks cash, checking, savings, credit cards, and loans. Transfers and credit card payments move money between accounts, and card purchases are counted as expenses when recorded.
- **Plan** tracks bills, subscriptions, expected paychecks, budgets, and savings goals. Confirm a recurring item when the money moves. A savings contribution earmarks money. Record a transfer separately if you move it between accounts.
- **Settings → Categories** lets you add, rename, reorder, or archive the starter categories.

New ledgers use **EGP**. Choose **EGP** or **USD** per entry. A foreign-currency entry keeps its original amount and uses the exchange rate you enter for balances and reports.

## Report Builder

Open **Reports → New report** to choose a chart, measure, row grouping, and column grouping. In a saved report, choose **Add tile**. Use slicers to filter by date, account, category, project, entry type, or original currency. **Spending** switches between donut, bars, and table while keeping your active filters. The chart legend and tables show amounts alongside their category names.

![Spending report with slicers, a category donut chart, and amounts in EGP](docs/screenshots/windows-spending.png)

**Budget vs. actual** groups planned spending, actual spending, and the difference by category and month.

![Budget vs Actual report with budget and spending amounts arranged by category and month](docs/screenshots/windows-budget-vs-actual.png)

- A **Calculated measure** can be a sum, difference, percentage, or trailing three months. Saved measures are available when editing report tiles. Percentages appear when their denominator is nonzero.
- **View entries** opens the transactions behind a number. **Open in Activity** continues with those transactions selected.
- Use **Save view** to revisit a report with its filters, or **Copy link** to bookmark a filtered report or an entry. Paste a copied link into **Open link** in Reports or Settings on the same Windows installation.
- **Export filtered CSV** exports transactions from the current report selection.

## Statements and planning

- Select **Settings → Statement import → Import CSV or Excel statement** to open a UTF-8 CSV file or an Excel `.xlsx` worksheet. Map the date, description, and signed amount columns, then review duplicate and transfer matches. Save a profile to reuse the mapping when another statement has the same headers.
- **Planning workspace** compares saved scenarios with a 90-day baseline forecast, including each scenario’s lowest balance, date, and ending balance.
- **Savings goal calculator** shows the equal monthly contribution needed for a target based on what you have saved and the time you have left. The calculation assumes no interest.
- Record assets and debt payments, reconcile statements, or save a month-close snapshot to export as PDF or Excel.

![Planning workspace with the 90-day cash forecast and scenario comparison](docs/screenshots/windows-planning.png)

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
