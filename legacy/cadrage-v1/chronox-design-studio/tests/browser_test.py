from pathlib import Path
from playwright.sync_api import sync_playwright
root=Path(__file__).resolve().parents[1]
with sync_playwright() as pw:
 browser=pw.chromium.launch(executable_path='/usr/bin/chromium',headless=True,args=['--no-sandbox'])
 page=browser.new_page(viewport={'width':1440,'height':900},accept_downloads=True)
 errors=[]; requests=[]; page.on('pageerror',lambda e: errors.append(str(e)));page.on('request',lambda r:requests.append(r.url))
 page.set_content((root/'CHRONOX_Interactive_Design_Studio.html').read_text(),wait_until='load');page.wait_for_selector('h1',timeout=8000)
 print('initial',page.locator('.today .metric').inner_text(),page.locator('.week .metric').inner_text(),page.locator('.week-details').inner_text())
 assert page.locator('.today .metric').inner_text()=='10h 03'
 assert page.locator('.week .metric').inner_text()=='82h 30'
 assert '50' in page.locator('.week-details').inner_text()
 assert page.locator('.session-clock strong').inner_text().startswith('01:56:')
 assert page.locator('.kpi').count()==2
 assert page.locator('.heatmap').count()==0
 assert page.locator('.project-list .project-row').count()==5
 page.get_by_role('button',name='7 j',exact=True).click(); assert page.locator('.chart-hit').count()==7
 page.get_by_role('button',name='90 j',exact=True).click();assert page.locator('.chart-hit').count()==90
 page.get_by_role('combobox',name='Moyenne glissante').select_option('30');assert '30 j' in page.locator('.chart-legend').inner_text()
 page.get_by_role('button',name='30 j',exact=True).click();page.get_by_role('combobox',name='Moyenne glissante').select_option('7')
 page.get_by_role('button',name='Explorer la journée').click();assert page.locator('h1').inner_text()=='Calendrier';assert '2026-12-13' in page.locator('.context-box').inner_text()
 for name in ['Vue générale','Historique','Analyses','Calendrier','Projets','Records et trophées','Paramètres','Vue générale']:
  page.locator('.sidebar').get_by_role('button',name=name,exact=True).click();assert page.locator('h1').inner_text()==name
 page.get_by_role('button',name='Pause',exact=True).click();assert page.locator('.session-clock strong').inner_text()=='00:00:00';page.get_by_role('button',name='Reprendre',exact=True).click();assert 'Session active' in page.locator('.session-clock').inner_text()
 page.get_by_role('combobox',name='Projet actif').select_option('atrox');assert page.get_by_role('combobox',name='Projet actif').input_value()=='atrox'
 page.get_by_role('button',name='Studio',exact=True).click();page.get_by_role('button',name='Jour',exact=True).click();assert page.locator('.ambience-day').count()==1
 page.get_by_label('Heatmap annuelle',exact=True).check();assert page.locator('.heatmap').count()==1
 page.get_by_label('Jeu de données').select_option('empty');assert page.locator('.today .metric').inner_text()=='—';assert page.locator('.empty-chart').count()==1
 page.get_by_label('Jeu de données').select_option('partial');assert page.locator('.week .metric').inner_text()!='82h 30'
 with page.expect_download() as di:page.get_by_role('button',name='Exporter JSON').click()
 print('export',di.value.suggested_filename)
 page.locator('input[type=file]').set_input_files({'name':'test.json','mimeType':'application/json','buffer':b'{"schema":1,"preferences":{"ambience":"Aube","opacity":3,"heatmap":true}}'})
 page.wait_for_function("document.querySelector('.ambience-dawn') !== null")
 assert page.get_by_label('Opacité des surfaces').input_value()=='70'
 assert page.locator('.heatmap').count()==1
 page.locator('input[type=file]').set_input_files({'name':'bad.json','mimeType':'application/json','buffer':b'bad'})
 page.wait_for_function("document.querySelector('[role=status]').textContent.includes('Import refus')")
 page.get_by_role('button',name='Réinitialiser',exact=True).click();assert page.locator('.today .metric').inner_text()=='10h 03';assert page.locator('.heatmap').count()==0
 page.get_by_role('button',name='Mode capture propre').click();assert page.locator('.studio-panel').count()==0
 for w,h in [(1920,1080),(1440,900),(1280,720),(1024,640)]:
  page.set_viewport_size({'width':w,'height':h});page.wait_for_timeout(200);page.locator('.main-content').evaluate('(el)=>el.scrollTop=0')
  dims=page.evaluate('''() => ({doc:document.documentElement.scrollWidth, viewport:innerWidth, main:document.querySelector('.main-content').scrollWidth, client:document.querySelector('.main-content').clientWidth, body:document.body.scrollWidth})''')
  print(w,h,dims);assert dims['doc']<=w and dims['main']<=dims['client']+1
  page.screenshot(path=str(root/f'tests/dashboard_{w}x{h}.png'))
 page.set_viewport_size({'width':1440,'height':900});page.get_by_role('button',name='Studio',exact=True).click();page.screenshot(path=str(root/'tests/studio_1440x900.png'))
 assert not errors,errors
 assert not [r for r in requests if r.startswith(('http://','https://'))],requests
 print('PASS: navigation, KPI, ranges, moving average, context, pause/reprise, attribution, studio, dataset modes, export, reset, four sizes, offline.')
 browser.close()
