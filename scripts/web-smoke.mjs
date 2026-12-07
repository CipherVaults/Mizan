import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {mkdir,readFile} from 'node:fs/promises';
import {resolve,sep} from 'node:path';
import {createRequire} from 'node:module';
import {emptyLedger,today} from '../dist/model.js';
const {chromium,webkit}=createRequire(import.meta.url)('playwright');
const browserType=process.env.MIZAN_TEST_BROWSER==='webkit'?webkit:chromium;
const root=resolve(process.env.MIZAN_WEB_ROOT || 'dist');
const screenshots=process.env.MIZAN_SCREENSHOTS;
if (screenshots) await mkdir(screenshots,{recursive:true});
let networkAvailable=true;
let shellRevision=1;
const mime={html:'text/html',js:'text/javascript',css:'text/css',wasm:'application/wasm',webmanifest:'application/manifest+json',woff2:'font/woff2',png:'image/png',svg:'image/svg+xml'};
const server=createServer(async(req,res)=>{
  if(!networkAvailable){req.socket.destroy();return;}
  const url=new URL(req.url,'http://localhost');
  if(!url.pathname.startsWith('/Mizan/')){res.writeHead(404).end();return;}
  const path=resolve(root,url.pathname.slice('/Mizan/'.length)||'index.html');
  if(!path.startsWith(root+sep)){res.writeHead(404).end();return;}
  try {
    let data=await readFile(path);
    if (path.endsWith(sep+'sw.js') && shellRevision>1) {
      data=data.toString().replace(/^(const version = '.*)';/, `$1-test-${shellRevision}';`);
    }
    res.writeHead(200,{'Content-Type':mime[path.split('.').at(-1)],'Cache-Control':'no-store'}).end(data);
  }
  catch{res.writeHead(404).end();}
});
await new Promise(done=>server.listen(0,'127.0.0.1',done));
const base='http://127.0.0.1:'+server.address().port+'/Mizan/';
const browser=await browserType.launch(process.env.MIZAN_CHROMIUM_PATH ? {executablePath:process.env.MIZAN_CHROMIUM_PATH,args:['--no-sandbox']} : {});
try {
  const context=await browser.newContext({viewport:{width:390,height:860},acceptDownloads:true});
  const page=await context.newPage();
  page.setDefaultTimeout(15000);
  const seed=emptyLedger();
  seed.transactions.push({id:'legacy',name:'Legacy item',type:'expense',amount:1700,account:'cash',category:'groceries',date:today(),note:'',project:''});
  await page.addInitScript(seed=>{
    if(!localStorage.getItem('mizan-ledger-v1')) localStorage.setItem('mizan-ledger-v1',JSON.stringify(seed));
  },seed);
  await page.goto(base);
  await page.getByText('Legacy item',{exact:true}).waitFor();
  await page.getByRole('button',{name:'New entry',exact:true}).click();
  await page.getByLabel('Amount',{exact:true}).fill('42');
  await page.getByLabel('Description').fill('Desktop parity expense');
  await page.getByRole('button',{name:'Save entry'}).click();
  await page.locator('#main').getByText('Desktop parity expense',{exact:true}).waitFor();
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('mizan-ledger-v1')).transactions.length),1);
  await page.getByRole('button',{name:'Settings',exact:true}).click();
  await page.getByText('Published by CipherVaults. Credits to Mohamed Sayed.').waitFor();
  await page.getByRole('button',{name:'Add import rule',exact:true}).click();
  await page.getByLabel('Description contains').fill('Cafe');
  await page.getByLabel('Suggest category').selectOption('food');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByRole('button',{name:'Import statement',exact:true}).click();
  await page.getByLabel('CSV or Excel statement').setInputFiles({
    name:'statement.csv',mimeType:'text/csv',buffer:Buffer.from(
      `Date,Description,Amount\r\n${today()},Cafe receipt,-3.00\r\n${today()},Desktop parity expense,-42.00\r\n`
    )
  });
  await page.getByRole('button',{name:'Continue',exact:true}).click();
  await page.getByLabel('Description column').selectOption('1');
  await page.getByLabel('Signed amount column').selectOption('2');
  await page.getByRole('button',{name:'Preview statement',exact:true}).click();
  const preview=page.getByRole('dialog',{name:'Review statement'});
  await preview.getByText('Possible duplicate. Review before including.').waitFor();
  assert.equal(await preview.getByRole('checkbox',{name:/Desktop parity expense/}).isChecked(),false);
  assert.equal(await preview.getByRole('combobox',{name:'Category'}).first().inputValue(),'food');
  await preview.getByRole('button',{name:'Import selected',exact:true}).click();
  await preview.waitFor({state:'hidden'});
  await page.getByRole('navigation').getByRole('button',{name:'Insights',exact:true}).click();
  await page.getByRole('button',{name:'Reports',exact:true}).click();
  await page.getByRole('button',{name:'Spending',exact:true}).click();
  await page.getByRole('heading',{name:'Spending by category'}).waitFor();
  await page.getByRole('columnheader',{name:'Category',exact:true}).waitFor();
  await page.getByRole('columnheader',{name:'Amount (EGP)',exact:true}).waitFor();
  await page.locator('.ring-caption').getByText(/62\.00/).waitFor();
  const groceries=page.getByRole('row',{name:/Groceries/});
  await groceries.getByText(/59\.00/).waitFor();
  assert.equal(await groceries.locator('.chart-swatch').count(),1);
  await groceries.getByRole('button',{name:'View entries'}).click();
  const reportDrawer=page.getByRole('dialog',{name:/Spending by category.*Groceries/});
  await reportDrawer.getByText('Desktop parity expense',{exact:true}).waitFor();
  await reportDrawer.getByRole('button',{name:'Open in Activity'}).click();
  const activity=page.locator('#main');
  await activity.getByText(/Spending by category.*Groceries.*59\.00 in the selected result/).waitFor();
  await activity.getByText('Desktop parity expense',{exact:true}).waitFor();
  await page.getByRole('button',{name:'Back to report'}).click();
  await page.getByRole('heading',{name:'Spending by category'}).waitFor();
  await page.getByRole('button',{name:'Cash flow',exact:true}).click();
  const slicer=page.locator('.slicer').filter({hasText:'Category'});
  await slicer.locator('summary').click();
  await slicer.getByRole('checkbox',{name:'Groceries',exact:true}).check();
  await slicer.getByRole('checkbox',{name:'Food & drink',exact:true}).check();
  await slicer.getByRole('button',{name:'Apply filters'}).click();
  await page.getByRole('button',{name:'Remove Category filter: Groceries',exact:true}).waitFor();
  const spending=page.locator('.report-grid section').filter({has:page.getByRole('heading',{name:'Spending by category'})});
  await spending.getByRole('row',{name:/Groceries/}).getByRole('button',{name:'Filter visuals'}).click();
  await page.getByRole('button',{name:/Clear chart selection.*Groceries/}).waitFor();
  const trend=page.locator('.report-grid section').filter({has:page.getByRole('heading',{name:'Net cash flow'})});
  await trend.getByRole('table').getByText(/59\.00/).waitFor();
  assert.equal(await trend.getByRole('table').getByText(/45\.00/).count(),0);
  if (screenshots) {
    await page.setViewportSize({width:1360,height:960});
    await page.evaluate(()=>window.scrollTo(0,0));
    await page.screenshot({path:resolve(screenshots,'reports.png')});
    await page.setViewportSize({width:390,height:860});
  }
  await page.getByRole('button',{name:'Copy link',exact:true}).click();
  await page.locator('#toast').getByText('Local link copied.').or(page.getByRole('dialog',{name:'Local report link'})).waitFor();
  let link=await page.evaluate(()=>{
    const storageKey=Object.keys(localStorage).find(key=>key.startsWith('mizan-local-link-v1-'));
    return '#link/'+storageKey?.slice('mizan-local-link-v1-'.length);
  });
  await page.goto(base+link);
  await page.getByRole('button',{name:/Clear chart selection.*Groceries/}).waitFor();
  await page.getByRole('button',{name:'Clear all',exact:true}).click();
  await page.getByRole('button',{name:'Activity',exact:true}).click();
  await page.getByRole('button',{name:/Desktop parity expense/}).click();
  await page.getByRole('button',{name:'Copy entry link'}).click();
  link=await page.evaluate(()=>{
    const storageKey=Object.keys(localStorage).find(key=>key.startsWith('mizan-local-link-v1-') && JSON.parse(localStorage[key]).kind==='entry');
    return '#link/'+storageKey?.slice('mizan-local-link-v1-'.length);
  });
  await page.goto(base+link);
  await page.getByRole('dialog',{name:'Edit entry'}).waitFor();
  assert.equal(await page.getByLabel('Description').inputValue(),'Desktop parity expense');
  await page.getByRole('button',{name:'Close',exact:true}).click();
  await page.getByRole('button',{name:'Open Reports',exact:true}).click();
  await page.getByRole('button',{name:'Report Builder',exact:true}).click();
  await page.getByLabel('Report name').fill('Monthly activity pivot');
  await page.getByLabel('Chart or table').selectOption('pivot');
  await page.getByRole('dialog').locator('select[name=column]').selectOption('month');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByRole('heading',{name:'Monthly activity pivot',exact:true}).waitFor();
  await page.getByRole('table',{name:'EGP amounts by category and month'}).waitFor();
  await page.getByRole('columnheader',{name:today().slice(0,7),exact:true}).waitFor();
  const food=page.getByRole('row',{name:/Food & drink/});
  await food.getByText(/3\.00/).first().waitFor();
  await food.getByRole('button',{name:'View entries'}).click();
  await page.getByRole('dialog').getByText('Cafe receipt',{exact:true}).waitFor();
  await page.getByRole('dialog').getByRole('button',{name:'Close',exact:true}).click();
  await page.getByRole('button',{name:'Plan',exact:true}).click();
  await page.getByRole('button',{name:'Planning workspace'}).click();
  await page.getByRole('button',{name:'Add asset'}).click();
  await page.getByLabel('Asset name').fill('Test car');
  await page.getByLabel('Value in ledger currency').fill('44000');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByText('Test car',{exact:true}).waitFor();
  await page.getByRole('button',{name:'Add scenario'}).click();
  await page.getByLabel('Scenario name').fill('Later purchase');
  await page.getByLabel('Amount',{exact:true}).fill('100');
  await page.getByRole('button',{name:'Save',exact:true}).click();
  await page.getByText('Lowest projected cash balance',{exact:true}).waitFor();
  await page.waitForFunction(()=>navigator.serviceWorker.controller?.state==='activated');
  shellRevision=2;
  await Promise.all([
    page.waitForEvent('framenavigated', {predicate:frame=>frame===page.mainFrame()}),
    page.evaluate(()=>window.dispatchEvent(new Event('online')))
  ]);
  await page.getByText('Test car',{exact:true}).waitFor();
  networkAvailable=false;
  await page.reload();
  await page.getByText('Test car',{exact:true}).waitFor();
  await page.getByRole('navigation').getByRole('button',{name:'New entry',exact:true}).click();
  const editor=page.getByRole('dialog',{name:'New entry'});
  await editor.getByLabel('Amount',{exact:true}).fill('10');
  assert.equal(await editor.getByLabel('Currency',{exact:true}).inputValue(),'EGP');
  await editor.getByLabel('Currency',{exact:true}).selectOption('USD');
  await editor.getByLabel('Description').fill('Offline USD entry');
  const rate=editor.getByLabel(/Exchange rate/);
  await rate.fill('0');
  await editor.getByRole('button',{name:'Save entry'}).click();
  await editor.getByRole('alert').waitFor();
  assert.equal(await editor.getByLabel('Description').inputValue(),'Offline USD entry');
  await rate.fill('50');
  await editor.getByText(/Ledger amount.*500\.00/).waitFor();
  if (screenshots) await page.screenshot({path:resolve(screenshots,'mobile-usd-entry.png')});
  await editor.getByRole('button',{name:'Save entry'}).click();
  await editor.waitFor({state:'hidden'});
  await page.getByRole('navigation').getByRole('button',{name:'Activity',exact:true}).click();
  await page.locator('#main').getByText('Offline USD entry',{exact:true}).waitFor();
  await page.getByRole('button',{name:'Settings',exact:true}).click();
  await page.getByRole('button',{name:'Set password',exact:true}).click();
  const lockSetup=page.getByRole('dialog',{name:'Set a password'});
  await lockSetup.getByLabel('Password',{exact:true}).fill('Smoke test lock password');
  await lockSetup.getByLabel('Confirm password').fill('Smoke test lock password');
  await lockSetup.getByRole('button',{name:'Save password'}).click();
  await page.getByRole('button',{name:'Lock now',exact:true}).click();
  await page.getByRole('heading',{name:'Mizan is locked'}).waitFor();
  await page.getByLabel('Password',{exact:true}).fill('Wrong password');
  await page.getByRole('button',{name:'Unlock',exact:true}).click();
  await page.getByText('Incorrect password. Try again.').waitFor();
  await page.reload();
  await page.getByRole('heading',{name:'Mizan is locked'}).waitFor();
  await page.getByLabel('Password',{exact:true}).fill('Smoke test lock password');
  await page.getByRole('button',{name:'Unlock',exact:true}).click();
  await page.getByRole('heading',{name:'Settings',exact:true}).waitFor();
  console.log(`Passed ${process.env.MIZAN_TEST_BROWSER || 'chromium'} migration, statement review, slicers, drill-through, local links, planning, offline USD entry, automatic updates, and App lock.`);
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
