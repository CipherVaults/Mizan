# Mizan

**[Open the web app](https://ciphervaults.github.io/Mizan/)** · **[Windows downloads](https://github.com/CipherVaults/Mizan/releases)**

Mizan is a local-first personal finance app. Log expenses and income by hand, track your account balances, and see how your budget and net worth change over time.

## Windows, iPhone, and Android

Mizan’s native desktop app uses Rust, Iced, and SQLite. The PWA uses the same financial engine through WebAssembly and saves your ledger in IndexedDB. Both apps run locally and support the same encrypted ledger backups.

Windows and the web app use the same Source Sans 3 typography and navy and blue design in light and dark themes. The sample ledger is available on both platforms.

- Install **Mizan-Setup.exe** from GitHub Releases on 64-bit Windows. The installer adds a **Mizan** desktop shortcut and a Start menu shortcut for the current user. Windows stores the ledger in `%LOCALAPPDATA%\Mizan`, where it remains available after an installer upgrade. In Settings, **Check for updates** opens the official releases page. [GitHub Releases](https://github.com/CipherVaults/Mizan/releases)
- Open **Mizan on GitHub Pages** in a browser or install it from your phone’s home-screen menu. Existing browser ledgers migrate into IndexedDB on the same address. If your ledger was stored at the former AbyssWatcher2 Pages address, open that installation offline if you have its cached copy, export an encrypted backup, then restore it on the CipherVaults site. Browser storage belongs to each address. [GitHub Pages](https://ciphervaults.github.io/Mizan/)
- Use **Restore backup** to replace a ledger, or **Merge backup** to review additions and choose which version to keep when records conflict.

## Get started

1. Open the app and explore the sample ledger.
2. Choose **Open my ledger** to start your own, then tap **+** or **New entry** to log a transaction.
3. Use **Settings → Data & backups** to save a copy of your ledger.

On Windows and in the browser, press **Ctrl+F** to search the Activity table or open **Find an entry** from another page. Activity shows an **Undo** action after an edit or deletion. In **New entry**, open **More details** for notes, projects, and favorites.

![Native Mizan desktop app showing net cash flow, spending by category, and account balances](docs/screenshots/native-overview-egp.png)

## What you can track

- **Activity.** Log income, expenses, and transfers. Search the ledger, split purchases across categories, link refunds, and save favorite entries.
- **Accounts.** Start with Cash and Credit card, or add accounts from the Accounts screen. Transfers and credit card payments move balances without adding expenses.
- **Plan.** Track bills, subscriptions, and expected paychecks. Confirm when money moves. Set budgets and savings goals, and tag entries to trips or projects.
- **Insights.** Compare periods, see spending by category and income by source, and keep a monthly review note.

## Categories and currencies

Mizan includes 32 starter categories, from Health & pharmacy and Education to Rental income. All active categories appear in the pickers for entries, split expenses, recurring items, and budgets. Add, rename, reorder, or archive categories in **Settings → Categories**.

New ledgers use **EGP**. Choose **EGP** or **USD** when logging an entry. For a USD entry in an EGP ledger, enter the exchange rate to include it in your EGP balances and reports. Activity and CSV export keep both amounts. Existing ledgers retain their currency and amounts.

## Screenshots

<p>
  <img src="docs/screenshots/mobile-planning-egp.png" width="290" alt="Planning workspace and 90-day cash forecast on a phone">
  <img src="docs/screenshots/mobile-usd-entry.png" width="290" alt="Dark-mode USD expense entry with the EGP exchange rate and Education category">
</p>

![Mizan Reports in a browser showing spending by category and filters for dates, account, category, and project](docs/screenshots/desktop-reports-egp.png)

Screenshots show the sample ledger. The USD entry uses an illustrative exchange rate.

## Reports and planning

Use **Reports** to set a date range and select one or more accounts, categories, projects, entry types, and original currencies. Select a chart point or use **Filter** on a table result to filter the other transaction visuals. **View entries** shows the records behind a result and its subtotal. Budget tiles use date and category filters. Balance, debt, and net-worth tiles use dates and accounts. Arrange your tiles, save filtered views, or export the matching transactions as CSV.

- Open **Report Builder** to create a dashboard with your choice of chart, measure, rows, and columns. **Budget vs Actual** includes monthly pivots for budget, actual spending, and remaining budget by category. **Spending** can switch between donut, bars, and table with its filters in place.
- Create a **Calculated measure** for a sum, difference, percentage, or trailing three months. Select the saved measure when building another report. Mizan displays a percentage only where the denominator is nonzero.
- From **Settings**, import a UTF-8 CSV or an Excel `.xlsx` worksheet. Map its date, description, and signed amount columns. Save the mapping as an import profile to reuse across statements with the same headers. Review possible matches and duplicates before committing entries.
- In **Planning workspace**, compare saved scenarios with the baseline by lowest balance, date, and ending balance. **Savings goal seek** uses the target, amount already saved, first payment date, and deadline to calculate equal monthly contributions without interest.

Charts show exact amounts alongside their category, account, project, entry type, or date. Donut charts pair each slice color with its label and amount. Pivot and stacked reports label both dimensions, so you can see which group each number belongs to.

Use **Copy link** on a filtered report or **Copy entry link** in an entry. Open the URL in the same browser profile or paste the desktop link into **Open link** on the same Windows installation. The link identifies a view or entry stored in the local ledger and contains no transaction details.

Use **Planning workspace** on the web or **Plan** and **Accounts** on Windows to record asset values and debt payments, reconcile statements, and compare a purchase, late payday, or extra debt payment with the 90-day cash forecast. Saved month-close snapshots export to PDF and Excel. CSV statement import lets you map columns, review possible duplicates, and apply category suggestions from your rules.

## Run locally

Install the pinned Rust toolchain, the WebAssembly target, and the matching Wasm bindings tool. Then build the browser engine and serve the static files with Python 3.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.130
./scripts/build-web.sh
python3 -m http.server 4173 --directory dist --bind 127.0.0.1
```

Open [http://localhost:4173](http://localhost:4173).

## Home-screen installation and offline use

Open the live app online once so it can prepare for offline use. Mizan checks for updates when you open it, return to it, or reconnect to the internet. It reloads automatically when an update is ready and you’ve finished editing. **Settings → App updates → Check for updates** also runs a manual check.

- **iPhone (Safari)** — Tap **Share → Add to Home Screen**.
- **Android (Chrome)** — From the menu, choose **Install app** or **Add to Home screen**.

## Data and backups

Mizan runs without sign-in or bank connections. Ledger data in the browser and Windows database is stored as plaintext on its device. Use **Settings** to save a password-encrypted backup before moving devices, clearing browser data, or uninstalling. Keep the backup password separately. Anyone with an unencrypted backup or CSV can read it.

**Settings → App lock** asks for a password when Mizan opens and gives you a **Lock now** action. The app lock protects the contents of the window. Windows permissions or browser storage control access to the local ledger file. App lock settings belong to this installation or browser profile. The encrypted backup password is set separately.

## How amounts are counted

- Choose **Credit card** in the Account field when recording a card purchase. It increases the amount owed. To record a payment, open **Accounts → Credit card → Pay card** and choose the account the money came from.
- Refunds reduce spending in the period when they’re received. Refunds on split purchases apply to the original categories in entry order.
- Recurring items appear as upcoming or overdue until you confirm them. Confirming records one transaction.
- Savings contributions track earmarked money. Record an account transfer separately when moving it.

## Development

Run these checks from the repository root.

```sh
cargo test --locked --workspace
npm run build
npm test
```

Run the native desktop app with `cargo run --locked -p mizan`. On Windows, build the release binary with `cargo build --release --locked -p mizan` and run NSIS against `packaging/installer.nsi` from the packaging directory.

GitHub Actions builds the Windows installer and verifies installation, retention of a test ledger across an upgrade, and startup of the installed app. The Pages workflow builds the shared WebAssembly engine and tests the PWA in Chromium and WebKit before publishing the static assets. Each deployment uses its commit SHA to version the offline cache.

## Credits

Published by **CipherVaults**.

Credits to **Mohamed Sayed**.
