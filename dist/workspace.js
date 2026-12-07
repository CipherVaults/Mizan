import {addDays, cycleKey, minor, moveMonth, today, uid} from './model.js';
import {decryptBackup, isEncryptedBackup, readBackup} from './backup.js';

const measures = ['income','spending','cash flow','budget','budget actual','budget variance','balance','debt','net worth'];
const operands = ['income','spending','cash flow','budget','budget actual'];
const calculations = ['difference','sum','percentage','trailing 3 months'];
const groups = ['none','month','day','category','account','project','type'];
const charts = ['metric','line','bar','stacked bar','donut','table','pivot'];
const groupNames = {none:'Result',month:'Month',day:'Date',category:'Category',account:'Account',project:'Project',type:'Entry type'};
const typeNames = {income:'Income',expense:'Expense',transfer:'Transfer',refund:'Refund'};
const chartColors = ['#367a66','#c88f5b','#6b8cac','#a3789b','#899763','#147577'];
const builtins = {
  'Cash flow': [{title:'Net cash flow',chart:'line',measure:'cash flow',group:'day'},{title:'Spending by category',chart:'donut',measure:'spending',group:'category'},{title:'Income by source',chart:'bar',measure:'income',group:'category'}],
  'Spending': [{title:'Spending by category',chart:'donut',measure:'spending',group:'category'}],
  'Budget vs Actual': [['Budget','budget'],['Actual spending','budget actual'],['Budget remaining','budget variance']]
    .map(([title,measure])=>({title,chart:'pivot',measure,group:'category',column:'month',width:2})),
  'Budgets': [{title:'Budget remaining',chart:'bar',measure:'budget variance',group:'category'}],
  'Net worth & debt': [{title:'Net worth',chart:'line',measure:'net worth',group:'month'},{title:'Debt by account',chart:'table',measure:'debt',group:'account'}],
};
export const emptyExtras = ledger => ({
  assets:[],debtPlans:[],rules:[],reconciliations:[],scenarios:[],reports:[],measures:[],importProfiles:[],monthCloses:[],tombstones:{},...ledger,
});

export function workspace(ui) {
  const { e, button, panel, heading, label, select, textInput, dateInput, textArea, showDialog, empty,
    get, calc, update, render, download, money, notify, put, drop, dialog, drill, snapshot, replace, personal, copyLink, icon, workbook } = ui;
  let active = 'Cash flow';
  let filter = {};
  let scenarioId = '';
  let spendingMode = 'donut';
  let point;
  const defaults = () => ({from:`${cycleKey(today(),get().settings.startDay)}-${String(get().settings.startDay).padStart(2,'0')}`,through:today(),account:'',category:'',project:''});
  const currentFilter = () => {
    const query={...defaults(),...filter};
    return {...query,from:query.from || null,through:query.through || null,point:point?.value};
  };
  const option = values => values.map(value=>[value,value]);
  const names = rows => rows.map(row=>[row.id,row.name]);
  const accounts = () => names(get().accounts);
  const categories = () => names(get().categories.filter(c=>!c.archived));
  const field = (name, caption, value = '', attrs = 'required') => label(caption,textInput(name,value,attrs));
  const date = (caption, value = today(), name = 'date', required = true) => label(caption,dateInput(name,value,required));
  const amount = (name = 'amount',caption = 'Amount',value = '') => field(name,caption,value,'required inputmode="decimal"');
  const picker = (name, caption, choices, value) => label(caption,select(name,choices,value,`aria-label="${e(caption)}"`));
  const positive = value => {
    const amount = minor(value);
    if (!(amount > 0)) throw new Error('Enter an amount greater than zero.');
    return amount;
  };
  const number = value => {
    const total = minor(value);
    if (!Number.isSafeInteger(total)) throw new Error('Enter a valid amount.');
    return total;
  };
  const name = value => {
    const text = value.trim();
    if (!text || text.length > 100) throw new Error('Enter a name up to 100 characters.');
    return text;
  };
  const pickName = id => [...get().categories,...get().accounts,...get().projects].find(item=>item.id===id)?.name ?? (id || 'None');
  function groupLabel(group, key) {
    if (group==='type') return typeNames[key] || key;
    if (group==='category') return get().categories.find(item=>item.id===key)?.name ?? (key || 'Uncategorized');
    if (group==='account') return get().accounts.find(item=>item.id===key)?.name ?? (key || 'No account');
    if (group==='project') return get().projects.find(item=>item.id===key)?.name ?? (key || 'No project');
    return key;
  }
  const commandIcons = {'v1-add-report':'plus','v1-add-tile':'plus','v1-edit-tile':'edit','v1-save-view':'bookmark','v1-report-csv':'download','v1-drill':'activity','v1-link':'link','v1-clear':'close','v1-clear-point':'close','v1-point':'filter','v1-statement':'upload','v1-merge':'merge','v1-rule':'plus','v1-month-pdf':'download','v1-month-xlsx':'download'};
  const act = (label,command,id,attrs='',style='secondary') => button(label,command,style,commandIcons[command],`${id === undefined ? '' : `data-id="${e(id)}"`} ${attrs}`);
  const cellAmount = cell => cell.percentage && !get().settings.hide ? `${(cell.amount/100).toFixed(2)}%` : money(cell.amount);
  const amountCell = amount => `<span class="sign">${e(money(amount))}</span>`;
  const list = (rows, caption = 'Nothing recorded yet.') => rows.join('') || empty(caption);
  const line = (title, value = '', actions = '') => `<div class="summary-row"><span>${e(title)}</span><span>${value} ${actions}</span></div>`;
  const saveForm = (title,body,apply,submit='Save') => showDialog(title,body,async data => {await apply(data);dialog.close();},{submit});
  const tilesFor = () => report()?.tiles ?? (active === 'Spending' ? builtins.Spending.map(tile=>({...tile,chart:spendingMode})) : builtins[active]) ?? builtins['Cash flow'];
  const calculationFor = tile => get().measures.find(measure=>'custom:'+measure.id===tile.measure);
  const baseQuery = () => ({...currentFilter(),point:undefined});
  const rowsFor = (tile,tileId) => calc({op:'report',measure:tile.measure,group:tile.group,column:tile.column || '',filter:point?.source === tileId ? baseQuery() : currentFilter(),date:today()});
  const selectable = tile => ['income','spending','cash flow'].includes(tile.measure) && (tile.group !== 'none' || !!tile.column && tile.column !== 'none');
  const position = (tile,cell) => ({group:tile.group,row:cell.row,column_group:tile.column || '',column:cell.column});
  const samePoint = (a,b) => a && a.group===b.group && a.row===b.row && (a.column_group || '')===b.column_group && (a.column || '')===b.column;
  const pointAttrs = (tileId,index) => `data-action="v1-point" data-id="${e(tileId)}" data-cell="${index}"`;
  const drillButton = (cell,tileId,index) => cell.ids.length ? act('View entries','v1-drill',tileId,`data-cell="${index}"`,'ghost') : '';
  const selectButton = (cell,tile,tileId,index) => selectable(tile) ? act('Filter visuals','v1-point',tileId,`data-cell="${index}" aria-pressed="${!!samePoint(currentFilter().point,position(tile,cell))}"`,'ghost') : '';
  const scope = {balance:'Date and account filters',debt:'Date and account filters','net worth':'Date and account filters','budget variance':'Date and category filters'};

  function slicer(key,label,options,query) {
    const selectedValues = query.slicers?.[key] ?? (query[key] ? [query[key]] : []);
    return `<details class="slicer"><summary>${icon('filter',14)}${e(label)}${selectedValues.length ? ` <span class="slicer-count">${selectedValues.length}</span>` : ''}</summary>
      <div class="slicer-options">${options.map(([value,caption])=>`<label><input type="checkbox" name="${key}" value="${e(value)}" ${selectedValues.includes(value)?'checked':''}> ${e(caption)}</label>`).join('') || '<p class="small muted">No options</p>'}<button type="submit" class="ghost">${icon('check',15)}Apply filters</button></div></details>`;
  }

  const swatch = color => color ? `<span class="chart-swatch" style="--series:${color}" aria-hidden="true"></span>` : '';
  const hasColumns = tile => !!tile.column && tile.column!=='none';
  const cellLabel = (tile,cell) => [groupLabel(tile.group,cell.row),...(hasColumns(tile)?[groupLabel(tile.column,cell.column)]:[])].join(' · ');
  function cellsTable(cells,tile,tileId,pivot,colors) {
    const columns = [...new Set(cells.map(row=>row.column))];
    const percentage=cells.some(cell=>cell.percentage);
    const display=cell=>`<span class="sign">${e(cellAmount(cell))}</span>`;
    const rowHeading=groupNames[tile.group];
    const columnHeading=groupNames[tile.column];
    const rowLabel=key=>e(groupLabel(tile.group,key));
    const columnLabel=key=>e(groupLabel(tile.column,key));
    if (pivot && hasColumns(tile)) {
      const rows=[...new Set(cells.map(cell=>cell.row))];
      const values = new Map(cells.map((cell,index)=>[JSON.stringify([cell.row,cell.column]),{...cell,index}]));
      const total = entries => entries.reduce((sum,entry)=>sum + (entry?.amount ?? 0),0);
      return `<div class="report-scroll"><table class="report-table"><caption>${e(percentage?'Percentages':get().settings.currency+' amounts')} by ${e(rowHeading.toLowerCase())} and ${e(columnHeading.toLowerCase())}</caption><thead><tr><th scope="col">${e(rowHeading)}</th>${columns.map(c=>`<th scope="col">${swatch(colors?.get(c))}${columnLabel(c)}</th>`).join('')}<th scope="col">Total</th></tr></thead>
        <tbody>${rows.map(row=>`<tr><th scope="row">${rowLabel(row)}</th>${columns.map(col=>{const cell=values.get(JSON.stringify([row,col]));return `<td>${cell ? display(cell)+selectButton(cell,tile,tileId,cell.index)+drillButton(cell,tileId,cell.index) : '—'}</td>`;}).join('')}<td>${percentage?'—':amountCell(total(cells.filter(c=>c.row===row)))}</td></tr>`).join('')}
        ${percentage?'':`<tr><th>Total</th>${columns.map(col=>`<td>${amountCell(total(cells.filter(c=>c.column===col)))}</td>`).join('')}<td>${amountCell(total(cells))}</td></tr>`}</tbody></table></div>`;
    }
    return `<div class="report-scroll"><table class="report-table"><thead><tr><th scope="col">${rowHeading}</th>${hasColumns(tile)?`<th scope="col">${columnHeading}</th>`:''}<th scope="col">${percentage?'Percentage':`Amount (${e(get().settings.currency)})`}</th><th scope="col">Actions</th></tr></thead><tbody>${cells.map((cell,index)=>`<tr><th scope="row">${swatch(colors?.[index])}${rowLabel(cell.row)}</th>${hasColumns(tile)?`<td>${columnLabel(cell.column)}</td>`:''}<td>${display(cell)}</td><td>${selectButton(cell,tile,tileId,index)}${drillButton(cell,tileId,index)}</td></tr>`).join('')}</tbody></table></div>`;
  }
  function chart(cells, tile, tileId) {
    if (!cells.length) return empty('No records match this view.');
    if (cells.some(cell=>cell.percentage) || get().settings.hide || ['table','pivot'].includes(tile.chart)) return cellsTable(cells,tile,tileId,tile.chart==='pivot');
    const max = cells.reduce((largest,{amount})=>Math.max(largest,Math.abs(amount)),1);
    if (tile.chart === 'metric') {
      return `<p class="report-metric">${amountCell(cells.reduce((sum,cell)=>sum+cell.amount,0))}</p>`+
        (tile.group!=='none' || hasColumns(tile) ? cellsTable(cells,tile,tileId,false) : '');
    }
    if (tile.chart === 'line') {
      if (cells.length===1) return `<p class="report-metric">${amountCell(cells[0].amount)}</p>`+cellsTable(cells,tile,tileId,false);
      const points=cells.map((cell,index)=>[22+556*index/Math.max(1,cells.length-1),80-60*cell.amount/max]);
      const line=`<svg class="report-line" viewBox="0 0 600 160" preserveAspectRatio="none" role="img" aria-label="${e(tile.title)} chart"><path d="M20 20H580M20 80H580M20 140H580" stroke="currentColor" opacity=".2" fill="none"/><polyline fill="none" stroke="currentColor" stroke-width="3" vector-effect="non-scaling-stroke" points="${points.map(pair=>pair.join(',')).join(' ')}"/>${points.map(([x,y],i)=>`<circle cx="${x}" cy="${y}" r="${samePoint(currentFilter().point,position(tile,cells[i])) ? 8 : 5}" fill="currentColor" ${selectable(tile) ? pointAttrs(tileId,i) : ''}><title>${e(groupLabel(tile.group,cells[i].row))} · ${e(money(cells[i].amount))}</title></circle>`).join('')}</svg>`;
      const scale=`<div class="chart-scale" aria-hidden="true">${[max,0,-max].map(amountCell).join('')}</div>`;
      const axis=`<div class="chart-dates"><span>${e(groupLabel(tile.group,cells[0].row))}</span><span>${e(groupLabel(tile.group,cells.at(-1).row))}</span></div>`;
      return `<div class="labeled-chart">${scale}<div>${line}${axis}</div></div>`+cellsTable(cells,tile,tileId,false);
    }
    if (tile.chart === 'donut' && cells.every(c=>c.amount>=0) && cells.some(c=>c.amount>0)) {
      const total=cells.reduce((sum,c)=>sum+c.amount,0);
      const colors=cells.map((c,i)=>c.amount ? chartColors[i%chartColors.length] : null);
      let p=0;
      const ring=cells.map((c,i)=>{
        const start=p;
        const amount=c.amount/total*100;
        p+=amount;
        return amount ? `<circle cx="50" cy="50" r="38" pathLength="100" fill="none" stroke="${colors[i]}" stroke-width="${samePoint(currentFilter().point,position(tile,c)) ? 16 : 12}" stroke-dasharray="${amount} ${100-amount}" stroke-dashoffset="${-start}" ${selectable(tile) ? pointAttrs(tileId,i) : ''}><title>${e(cellLabel(tile,c))} · ${e(money(c.amount))}</title></circle>` : '';
      }).join('');
      return `<div class="report-ring-total"><svg class="report-ring" viewBox="0 0 100 100" role="img" aria-label="${e(tile.title)} chart">${ring}</svg><div class="ring-caption"><small>Total</small>${amountCell(total)}</div></div>`+cellsTable(cells,tile,tileId,false,colors);
    }
    if (tile.chart === 'stacked bar' && hasColumns(tile) && cells.every(cell=>cell.amount>=0)) {
      const rows=[...new Set(cells.map(c=>c.row))];
      const columns=[...new Set(cells.map(c=>c.column))];
      const colors=new Map(columns.map((key,index)=>[key,chartColors[index%chartColors.length]]));
      const largest=Math.max(1,...rows.map(row=>cells.filter(c=>c.row===row).reduce((sum,c)=>sum+Math.abs(c.amount),0)));
      return rows.map(row=>`<div class="stacked-row"><span>${e(groupLabel(tile.group,row))}</span><div class="stacked-track">${cells.map((cell,i)=>cell.row===row && cell.amount>0 ? `<button type="button" aria-label="Filter ${e(groupLabel(tile.column,cell.column)+' '+money(cell.amount))}" ${pointAttrs(tileId,i)} style="width:${cell.amount/largest*100}%;background:${colors.get(cell.column)}" ${selectable(tile)?'':'disabled'}></button>` : '').join('')}</div>${amountCell(cells.filter(cell=>cell.row===row).reduce((sum,cell)=>sum+cell.amount,0))}</div>`).join('')+cellsTable(cells,tile,tileId,true,colors);
    }
    return cells.map((cell,index)=>`<div class="report-bar-row"><button type="button" class="report-bar" ${pointAttrs(tileId,index)} aria-pressed="${!!samePoint(currentFilter().point,position(tile,cell))}" ${selectable(tile)?'':'disabled'}><span>${e(groupLabel(tile.group,cell.row))}${hasColumns(tile)?`<small>${e(columnHeadingLabel(tile,cell))}</small>`:''}</span><i class="${cell.amount<0?'negative-bar':''}" style="width:${Math.abs(cell.amount)/max*100}%"></i>${amountCell(cell.amount)}</button>${drillButton(cell,tileId,index)}</div>`).join('');
  }
  const columnHeadingLabel = (tile,cell) => `${groupNames[tile.column]} · ${groupLabel(tile.column,cell.column)}`;
  function reportsPage() {
    const saved = get().reports.find(report=>report.id===active);
    const query = currentFilter();
    const tab = (id,label) => act(label,'v1-report',id,`aria-pressed="${active===id}"`,'ghost');
    const tabs = Object.keys(builtins).map(key=>tab(key,key)).join('');
    const custom = get().reports.map(r=>tab(r.id,r.name)).join('');
    const dimensions = [['account','Account',accounts()],['category','Category',names(get().categories)],['project','Project',names(get().projects)],['kind','Type',[['expense','Expense'],['income','Income'],['transfer','Transfer'],['refund','Refund']]],['currency','Currency',option([...new Set([get().settings.currency,'EGP','USD'])])]];
    const dateChip=query.from || query.through ? act(`${query.from || 'Any date'} to ${query.through || 'Any date'} ×`,'v1-clear-dates',undefined,'aria-label="Remove date filter"','ghost') : '';
    const chips = dimensions.flatMap(([key,label,options])=>(query.slicers?.[key] ?? (query[key] ? [query[key]] : [])).map(value=>button(options.find(([id])=>id===value)?.[1] ?? value,'v1-remove-slicer','ghost','close',`data-key="${key}" data-id="${e(value)}" aria-label="${e('Remove '+label+' filter: '+(options.find(([id])=>id===value)?.[1] ?? value))}"`))).join('');
    const controls = `<form class="report-filters" id="v1-filter"><div class="slicer-dates">${date('From',query.from,'from',false)}${date('Through',query.through,'through',false)}${act('Clear all','v1-clear',undefined,'','ghost')}</div><div class="slicer-bar">${dimensions.map(([key,label,options])=>slicer(key,label,options,query)).join('')}<button class="secondary" type="submit">${icon('check',15)}Apply dates</button></div></form>
      <div class="slicer-chips">${dateChip}${chips}${query.point ? act('Clear chart selection · '+groupLabel(query.point.group,query.point.row)+(query.point.column_group && query.point.column_group!=='none' ? ' · '+groupLabel(query.point.column_group,query.point.column) : ''),'v1-clear-point',undefined,'','ghost') : ''}</div>`;
    const tiles = tilesFor();
    const cards = tiles.map((tile,index)=>{
      try {
        const id=tile.id || String(index);
        return `<div class="${tile.width===2 || index===0 && tiles.length>1 ? 'report-wide' : ''}">${panel(tile.title,chart(rowsFor(tile,id),tile,id),saved ? act('Edit tile','v1-edit-tile',id,'','ghost') : active==='Spending' ? `<div class="inline-actions">${[['Donut','donut'],['Bars','bar'],['Table','table']].map(([caption,mode])=>act(caption,'v1-spending-mode',mode,`aria-pressed="${spendingMode===mode}"`,'secondary')).join('')}</div>` : '',scope[tile.measure] || (['budget','budget actual'].includes(tile.measure) ? 'Date and category filters' : '') || (calculationFor(tile) ? [calculationFor(tile).operation,calculationFor(tile).left,calculationFor(tile).right].filter(Boolean).join(' · ') : ''))}</div>`;
      } catch(error) {return panel(tile.title,empty(String(error)));}
    }).join('');
    return heading('Reports',act('Calculated measure','v1-measure',undefined,'','secondary')+act('Report Builder','v1-add-report',undefined,'','primary'))+`<div class="page-stack"><div class="inline-actions report-tabs">${tabs}${custom}</div>${controls}
      <div class="inline-actions">${act('Copy link','v1-link')}${act('Export filtered CSV','v1-report-csv')}${act('Save view','v1-save-view')}${saved ? act('Add tile','v1-add-tile',saved.id) : ''}</div><div class="split-grid report-grid">${cards}</div></div>`;
  }
  function planning() {
    const ledger=get();
    const points=calc({op:'forecast',date:today(),scenario:scenarioId});
    const low=points.reduce((low,p)=>!low || p.scenario<low.scenario?p:low,null);
    const highest=Math.max(...points.flatMap(p=>[p.baseline,p.scenario]));
    const lowest=Math.min(...points.flatMap(p=>[p.baseline,p.scenario]));
    const projection = key=>points.map((p,i)=>`${20+i*560/90},${128-(p[key]-lowest)*108/Math.max(1,highest-lowest)}`).join(' ');
    const scenarioName=ledger.scenarios.find(scenario=>scenario.id===scenarioId)?.name;
    const forecastValues=points.length ? `<div class="report-scroll"><table class="report-table"><thead><tr><th scope="col">Date</th><th scope="col">${swatch('#9eaa9d')}Baseline</th>${scenarioName?`<th scope="col"><span class="chart-swatch" style="--series:var(--accent)" aria-hidden="true"></span>${e(scenarioName)}</th>`:''}</tr></thead><tbody>${[points[0],points.at(-1)].map(p=>`<tr><th scope="row">${e(p.date)}</th><td>${amountCell(p.baseline)}</td>${scenarioName?`<td>${amountCell(p.scenario)}</td>`:''}</tr>`).join('')}</tbody></table></div>` : '';
    const forecast = `<div class="inline-actions">${picker('scenario','Scenario',[[ '','Baseline' ],...names(ledger.scenarios)],scenarioId)}${act('Add scenario','v1-scenario')}</div>
      ${low ? line('Lowest projected cash balance',amountCell(low.scenario)+` · ${e(low.date)}`) : ''}
      ${points.length && !ledger.settings.hide ? `<svg class="report-line" viewBox="0 0 600 150" role="img" aria-label="Cash balance forecast"><polyline points="${projection('baseline')}" fill="none" stroke="#9eaa9d" stroke-width="2"/>${scenarioName?`<polyline points="${projection('scenario')}" fill="none" stroke="currentColor" stroke-width="3"/>`:''}</svg>` : ''}${forecastValues}`;
    const scenarios=calc({op:'compare-scenarios',date:today()});
    const comparison=`<div class="report-scroll"><table class="report-table"><thead><tr>
      ${['Scenario','Lowest balance','On date','Ending balance','Vs baseline'].map(title=>`<th scope="col">${title}</th>`).join('')}
      </tr></thead><tbody>${scenarios.map(row=>`<tr><th scope="row">${e(row.name)}</th><td>${amountCell(row.lowest)}</td><td>${e(row.low_date)}</td><td>${amountCell(row.ending)}</td><td>${amountCell(row.change)}</td></tr>`).join('')}</tbody></table></div>`;
    const assets=ledger.assets.map(asset=>line(asset.name,amountCell(asset.valuations.filter(v=>v.date<=today()).sort((a,b)=>b.date.localeCompare(a.date))[0]?.amount ?? 0),act('Revalue','v1-value',asset.id)));
    const debt=ledger.debtPlans.map(plan=>line(plan.name,amountCell(plan.amount),act('Remove','v1-delete',plan.id,'data-section="debtPlans"')));
    const close=ledger.monthCloses.map(snapshot=>line(snapshot.period,amountCell(snapshot.income-snapshot.expense),act('Excel','v1-month-xlsx',snapshot.id)+act('PDF','v1-month-pdf',snapshot.id)));
    const statements=ledger.reconciliations.map(r=>line(`${pickName(r.account)} · ${r.date}`,amountCell(r.balance),act('Reopen','v1-delete',r.id,'data-section="reconciliations"')));
    return heading('Planning workspace')+`<div class="page-stack">${panel('90-day cash forecast',forecast)}${panel('Compare scenarios',comparison,act('Savings goal seek','v1-seek'))}<div class="split-grid">${panel('Assets',list(assets),act('Add asset','v1-asset'))}${panel('Debt plans',list(debt),act('Add plan','v1-debt'))}
      ${panel('Statements',list(statements),act('Reconcile','v1-reconcile'))}${panel('Month close',list(close),act('Close month','v1-month'))}</div></div>`;
  }
  function editTile(report, previous) {
    const title=previous?.title ?? '';
    const body=field('name',report ? 'Tile name' : 'Report name',title)
      +`<div class="form-grid">${picker('chart','Chart or table',option(charts),previous?.chart ?? 'bar')}${picker('measure','Measure',[...option(measures),...get().measures.map(m=>['custom:'+m.id,m.name])],previous?.measure ?? 'spending')}${picker('group','Rows',option(groups),previous?.group ?? 'category')}${picker('column','Columns',option(groups),previous?.column ?? 'none')}${picker('width','Width',[['1','Half'],['2','Full']],String(previous?.width ?? 1))}</div>`;
    const actions=previous ? act('Move up','v1-move-tile',previous.id,'data-step="-1"')+act('Move down','v1-move-tile',previous.id,'data-step="1"')+act('Remove tile','v1-remove-tile',previous.id) : '';
    showDialog(report ? 'Report tile' : 'New report',body,async data=>{
      const tile = {id:previous?.id ?? uid(),title:name(data.get('name')),chart:data.get('chart'),measure:data.get('measure'),group:data.get('group'),column:data.get('column'),width:Number(data.get('width'))};
      rowsFor(tile,tile.id);
      if (report) await update(next=>put(next.reports.find(r=>r.id===report.id).tiles,tile),'Tile saved.');
      else {
        const id=uid();
        await update(next=>next.reports.push({id,name:tile.title,filter:currentFilter(),tiles:[tile]}),'Report saved.');
        active=id;render();
      }
      dialog.close();
    },{actions});
  }
  function editAsset(asset) {
    saveForm(asset ? 'Asset valuation' : 'Add asset',(asset ? `<p>${e(asset.name)}</p>` : field('name','Asset name'))+date('Valuation date')+amount('amount','Value in ledger currency'),async data=>{
      const valuation={date:data.get('date'),amount:number(data.get('amount'))};
      await update(next=>{
        if (!asset) next.assets.push({id:uid(),name:name(data.get('name')),valuations:[valuation]});
        else {
          const record=next.assets.find(a=>a.id===asset.id);
          record.valuations=record.valuations.filter(v=>v.date!==valuation.date);
          record.valuations.push(valuation);
        }
      },'Valuation saved.');
    });
  }
  function editScenario() {
    const body=field('name','Scenario name')+picker('kind','Change',[['purchase','Purchase'],['delay','Late paycheck'],['debt','Extra debt payment'],['income','Extra income']],'purchase')
      +date('Date of the change')+amount('amount','Amount')+date('New date if delayed',addDays(today(),7),'delayed');
    saveForm('What-if scenario',body,async data=>{
      const kind=data.get('kind');const amount=positive(data.get('amount'));const start=data.get('date');
      const title=name(data.get('name'));
      const changes=[{date:start,amount:kind==='income' ? amount : -amount,name:title}];
      if (kind==='delay') {
        const end=data.get('delayed');
        if (end<=start) throw new Error('The new payday must be after the original date.');
        changes.push({date:end,amount,name:title});
      }
      const id=uid();
      await update(next=>next.scenarios.push({id,name:title,changes}),'Scenario saved.');
      scenarioId=id; render();
    });
  }
  function editDebt() {
    const ledger=get();
    const kinds = (...types)=>names(ledger.accounts.filter(a=>types.includes(a.type)));
    const body=field('name','Plan name')+picker('account','Debt account',kinds('card','loan'))
      +picker('from','Payment account',kinds('cash','checking','savings'))+date('First due date')+amount()
      +picker('interval','Repeats',option(['weekly','biweekly','monthly','quarterly','yearly']),'monthly');
    saveForm('Debt payment plan',body,async data=>update(next=>next.debtPlans.push({id:uid(),name:name(data.get('name')),account:data.get('account'),from:data.get('from'),amount:positive(data.get('amount')),start:data.get('date'),interval:data.get('interval')}),'Payment plan saved.'));
  }
  function reconcile() {
    saveForm('Reconcile statement',picker('account','Account',accounts())+date('Statement closing date')+amount('amount','Closing balance (negative for debt owed)'),async data=>{
      const account=data.get('account');const date=data.get('date');const balance=number(data.get('amount'));
      const actual=calc({op:'balance',account,date});
      if (actual!==balance) throw new Error(`Statement differs from the ledger by ${money(balance-actual)}.`);
      const entries=calc({op:'statement-ids',account,date});
      await update(next=>next.reconciliations.push({id:uid(),account,date,balance,entries}),'Statement reconciled.');
    });
  }
  function monthClose() {
    const ledger=get();const month=cycleKey(today(),ledger.settings.startDay);
    const end=addDays(`${month}-${String(ledger.settings.startDay).padStart(2,'0')}`,-1);
    const checks = ['Reviewed account and statement balances','Reviewed uncategorized or Other entries','Reviewed unpaid scheduled items'];
    const checklist = checks.map((item,index)=>`<label class="check"><input type="checkbox" name="review" value="${index}"> ${e(item)}</label>`).join('');
    saveForm('Close month',date('Closing date',end)+checklist+label('Review notes',textArea('notes','')),async data=>{
      const date=data.get('date');
      if (date>today()) throw new Error('Choose a closing date on or before today.');
      const period=cycleKey(date,ledger.settings.startDay);
      const from=`${period}-${String(ledger.settings.startDay).padStart(2,'0')}`;
      const {income,expense}=calc({op:'summary',filter:{from,through:date}});
      const accounts=Object.fromEntries(ledger.accounts.map(a=>[a.name,calc({op:'balance',account:a.id,date})]));
      const net_worth=calc({op:'net-worth',date});
      const notes=[data.get('notes').trim(),...data.getAll('review').map(index=>checks[Number(index)])].filter(Boolean).join('\n');
      await update(next=>next.monthCloses.push({id:uid(),period,date,income,expense,net_worth,notes,accounts}),'Month-close snapshot saved.');
    });
  }
  function createMeasure() {
    saveForm('Calculated measure', field('name','Name')+picker('operation','Calculation',option(calculations))
      +picker('left','First measure',option(operands),'budget')
      +picker('right','Second measure (for sum, difference, or percentage)',option(operands),'budget actual'),async data=>{
        await update(next=>next.measures.push({
          id:uid(),name:name(data.get('name')),operation:data.get('operation'),left:data.get('left'),right:data.get('right')
        }),'Measure saved. Select it in Report Builder.');
      });
  }
  function seekSavings() {
    showDialog('Savings goal seek',amount('target','Target amount')+amount('saved','Already saved','0.00')
      +date('First payment',today(),'first')+date('Deadline',addDays(today(),90),'deadline')
      +'<p class="muted">Uses equal monthly payments with no interest.</p>', data=>{
        const result=calc({op:'seek-savings',target:data.get('target'),saved:data.get('saved'),first:data.get('first'),deadline:data.get('deadline')});
        showDialog('Monthly savings required',line('Monthly contribution',amountCell(result.monthly))
          +line('Remaining target',amountCell(result.remaining))+line('Payments',e(result.payments))+line('Last payment',e(result.last)),null);
      },{submit:'Calculate'});
  }
  function readStatement() {
    showDialog('Import statement',picker('account','Account',accounts())
      +label('CSV or Excel statement',textInput('statement','','type="file" accept=".csv,.xlsx" required')),async data=>{
      const file=data.get('statement');
      if (!file.size || file.size>8*1024*1024) throw new Error('Choose a statement up to 8 MiB.');
      const account=data.get('account');
      if (!/\.xlsx$/i.test(file.name)) {
        mapStatement(account,await file.text());
        return;
      }
      const bytes=new Uint8Array(await file.arrayBuffer());
      const sheets=JSON.parse(workbook(bytes));
      showDialog('Choose worksheet',picker('sheet','Worksheet',option(sheets)),map=>{
        mapStatement(account,workbook(bytes,map.get('sheet')));
      },{submit:'Map columns'});
    },{submit:'Continue'});
  }
  function mapStatement(account,statement) {
    const headers=calc({op:'csv-headers',statement});
    const choices=headers.map((header,i)=>[String(i),header]);
    const profiles=[['','Map columns manually'],...names(get().importProfiles)];
    showDialog('Map columns',picker('profile','Import profile',profiles)
      +picker('date','Date column',choices)+picker('description','Description column',choices,'1')
      +picker('amount','Signed amount column',choices,'2')
      +field('profileName','Save this mapping as (optional)','','maxlength="100"')
      +'<label class="check"><input type="checkbox" name="day_first"> Day before month (manual mapping)</label><label class="check"><input type="checkbox" name="invert"> Reverse statement signs (manual mapping)</label>',map=>{
        const mapping=map.get('profile')?calc({op:'import-profile',id:map.get('profile'),statement}):
          {date:Number(map.get('date')),description:Number(map.get('description')),amount:Number(map.get('amount')),day_first:map.has('day_first'),invert:map.has('invert')};
        const profileName=map.get('profileName').trim();
        const profile=profileName?{id:uid(),name:profileName,date:headers[mapping.date].trim(),
          description:headers[mapping.description].trim(),amount:headers[mapping.amount].trim(),day_first:mapping.day_first,invert:mapping.invert}:undefined;
        if (profile && [profile.date,profile.description,profile.amount].some(header=>headers.filter(h=>h.trim()===header).length!==1)) {
          throw new Error('A reusable profile needs unique column names.');
        }
        const rows=calc({op:'csv-preview',account,statement,mapping});
        const active=get().categories.filter(c=>!c.archived);
        const preview=rows.map(r=>{
          const choices=active.filter(c=>c.type===(r.amount<0?'expense':'income'));
          const matched=get().transactions.filter(entry=>r.matches.includes(entry.id));
          const note=matched.length ? `<p class="small muted">${e(matched.some(entry=>entry.type==='transfer')?'Already recorded as a transfer.':'Possible duplicate. Review before including.')}</p>`
            : r.repeated_in_file ? '<p class="small muted">Repeated in this statement.</p>' : '';
          return `<div class="statement-row"><label class="check"><input type="checkbox" name="include" value="${r.row}" ${note?'':'checked'}> ${e(r.date)} · ${e(r.name)} · ${e(money(r.amount))}</label>
            ${note}${picker('category-'+r.row,'Category',names(choices),choices.some(c=>c.id===r.suggestion)?r.suggestion:choices[0]?.id)}</div>`;
        }).join('');
        saveForm('Review statement',preview || empty('No eligible rows.'),async checked=>{
          const ids=new Set(checked.getAll('include').map(Number));
          if (!ids.size) throw new Error('Choose rows to import.');
          await update(next=>{
            if (profile) next.importProfiles.push(profile);
            for (const row of rows.filter(r=>ids.has(r.row))) {
              next.transactions.push({id:uid(),name:row.name,type:row.amount<0?'expense':'income',amount:Math.abs(row.amount),
                account,category:checked.get('category-'+row.row),date:row.date,note:'',project:'',created:Date.now()});
            }
          },`${ids.size} statement rows imported.`);
        },'Import selected');
      },{submit:'Preview statement'});
  }
  function fileMerge() {
    if (!personal()) throw new Error('Open your personal ledger before merging a backup.');
    const expected=snapshot();
    function review(incoming) {
      const json=JSON.stringify(incoming);
      const result=calc({op:'merge-preview',incoming:json});
      const description=row=>row===null?'Remove':typeof row==='string'?row:row.name ?? row.title ?? row.date ?? 'Record';
      const fields=result.conflicts.map((c,i)=>picker('conflict-'+i,`${c.section} · ${description(c.local)} / ${description(c.incoming)}`,
        [['','Choose a version'],['local','Keep local'],['file','Use imported file']],''));
      saveForm('Review file merge',`<p>${result.additions} additions · ${result.conflicts.length} conflicts</p>`+fields.join(''),async data=>{
        const choices=result.conflicts.map((_,i)=>{
          const selected=data.get('conflict-'+i);
          if (!selected) throw new Error('Choose a version for each conflict.');
          return selected==='file';
        });
        const ledger=calc({op:'merge',incoming:json,choices});
        await replace(ledger,'Ledger merged.',expected);
      },'Merge ledger');
    }
    showDialog('Merge backup',label('Mizan backup',textInput('backup','','type="file" accept=".json,application/json" required')),async data=>{
      const parsed=await readBackup(data.get('backup'));
      if (!isEncryptedBackup(parsed)) {review(parsed);return;}
      showDialog('Unlock backup',field('password','Backup password','','type="password" required'),async credentials=>review(await decryptBackup(parsed,credentials.get('password'))),{submit:'Review merge'});
    },{submit:'Review file'});
  }
  const report = () => get().reports.find(r=>r.id===active);
  function setView(view) {
    if (!Object.hasOwn(builtins,view.report) && !get().reports.some(r=>r.id===view.report)) {
      throw new Error('This report is missing from your local ledger.');
    }
    active=view.report;
    filter={...view.filter,slicers:{...view.filter?.slicers}};
    for (const key of ['account','category','project','kind']) {
      if (filter[key] && !filter.slicers[key]?.length) filter.slicers[key]=[filter[key]];
      delete filter[key];
    }
    point=view.filter?.point ? {value:view.filter.point,source:view.source} : undefined;
    delete filter.point;
  }
  const state = () => ({report:active,filter:currentFilter(),source:point?.source});
  function picked(target) {
    const id=target.dataset.id;
    const tile=tilesFor().find((item,index)=>(item.id || String(index))===id);
    const cell=tile && rowsFor(tile,id)[Number(target.dataset.cell)];
    return {tile,cell,id};
  }
  const commands = {
    'v1-report': t=>{setView({report:t.dataset.id,filter:get().reports.find(r=>r.id===t.dataset.id)?.filter});render();},
    'v1-add-report': ()=>editTile(),
    'v1-measure': createMeasure,
    'v1-seek': seekSavings,
    'v1-spending-mode': t=>{spendingMode=t.dataset.id;render();},
    'v1-clear-dates': ()=>{filter={...filter,from:'',through:''};render();},
    'v1-add-tile': ()=>editTile(report()),
    'v1-edit-tile': t=>editTile(report(),report()?.tiles.find(tile=>tile.id===t.dataset.id)),
    'v1-save-view': ()=>saveForm('Save a filtered view',field('name','View name'),async data=>update(next=>next.reports.push({id:uid(),name:name(data.get('name')),tiles:tilesFor().map(tile=>({...tile,id:uid()})),filter:currentFilter()}),'View saved.')),
    'v1-link': ()=>copyLink({kind:'report',view:state()}),
    'v1-clear': ()=>{filter={from:'',through:''};point=undefined;render();},
    'v1-clear-point': ()=>{point=undefined;render();},
    'v1-remove-slicer': t=>{
      const {key,id}=t.dataset;
      filter={...filter,slicers:{...filter.slicers,[key]:(currentFilter().slicers?.[key] ?? []).filter(value=>value!==id)}};
      render();
    },
    'v1-point': t=>{
      const {tile,cell,id}=picked(t);
      if (!cell || !selectable(tile)) return;
      const value=position(tile,cell);
      point=samePoint(point?.value,value) ? undefined : {source:id,value};
      render();
      document.querySelector(`button[data-action="v1-point"][data-id="${CSS.escape(id)}"][data-cell="${t.dataset.cell}"]`)?.focus({preventScroll:true});
    },
    'v1-move-tile': async t=>{
      await update(next=>{
        const rows=next.reports.find(r=>r.id===active).tiles;
        const index=rows.findIndex(r=>r.id===t.dataset.id);const to=index+Number(t.dataset.step);
        if (index>=0 && to>=0 && to<rows.length) rows.splice(to,0,rows.splice(index,1)[0]);
      },'Tile moved.');
      dialog.close();
    },
    'v1-remove-tile': async t=>{
      await update(next=>{
        const tiles=next.reports.find(r=>r.id===active).tiles;
        if (tiles.length<=1) throw new Error('Keep at least one tile in a report.');
        drop(tiles,t.dataset.id);
      },'Tile removed.');
      dialog.close();
    },
    'v1-drill': t=>{
      const {tile,cell}=picked(t);
      if (cell?.ids.length) drill({ids:cell.ids,amount:cell.amount,percentage:cell.percentage,title:tile.title+' · '+cellLabel(tile,cell)},state());
    },
    'v1-report-csv': ()=>download('mizan-filtered.csv','text/csv;charset=utf-8',calc({op:'csv-export',filter:currentFilter()})),
    'v1-asset': ()=>editAsset(),
    'v1-value': t=>editAsset(get().assets.find(a=>a.id===t.dataset.id)),
    'v1-debt': editDebt,
    'v1-scenario': editScenario,
    'v1-reconcile': reconcile,
    'v1-month': monthClose,
    'v1-delete': t=>saveForm('Confirm change','<p>Apply this change to the ledger?</p>',async ()=>update(next=>drop(next[t.dataset.section],t.dataset.id),'Ledger updated.'),'Confirm'),
    'v1-statement': readStatement,
    'v1-rule': ()=>saveForm('Statement rule',field('text','Description contains')+picker('category','Suggest category',categories()),async data=>update(next=>next.rules.push({id:uid(),contains:name(data.get('text')),category:data.get('category')}),'Rule saved.')),
    'v1-merge':fileMerge,
    'v1-month-xlsx': t=>download('mizan-month.xlsx','application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',Uint8Array.from(calc({op:'month-export',id:t.dataset.id,format:'xlsx'}))),
    'v1-month-pdf': t=>download('mizan-month.pdf','application/pdf',Uint8Array.from(calc({op:'month-export',id:t.dataset.id,format:'pdf'}))),
  };
  return {reportsPage,planning,commands,setView,state,
    filter(data) {
      const from=data.get('from');
      const through=data.get('through');
      if (from && through && from>through) {notify('The start date must be on or before the end date.');return;}
      const slicers=Object.fromEntries(['account','category','project','kind','currency'].map(key=>[key,data.getAll(key)]));
      filter={from,through,slicers};
      point=undefined;
      render();
      document.querySelector('#v1-filter summary')?.focus({preventScroll:true});
    },
    setScenario(id) {scenarioId=id;render();},
    settings() {return [act('Import statement','v1-statement'),act('Add import rule','v1-rule'),act('Merge backup','v1-merge')].join('');}
  };
}
