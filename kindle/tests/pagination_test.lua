local Pagination=dofile('kindle/todo.koplugin/pagination.lua')
local chars
local document={buildSyntheticPageMap=function(_,value) chars=value end,
    getPageMap=function() local result={}; for i=1,math.ceil(100000/chars) do result[i]={} end;return result end}
local calibrated,count=Pagination.calibrate(document,100)
assert(count==100 and calibrated==chars,'La paginación fija alcanza el total solicitado')
local saved={}
local ui={doc_settings={saveSetting=function(_,k,v) saved[k]=v end},
    pagemap={has_pagemap=true,has_pagemap_document_provided=true}}
assert(Pagination.enable(ui))
assert(saved.pagemap_use_page_labels and ui.pagemap.use_page_labels)
assert(not Pagination.enable(ui),'Activar una sola vez sin recargar el libro')
ui.pagemap.use_page_labels=false
ui.pagemap.chars_per_synthetic_page=1500
assert(not Pagination.enable(ui),'No confundir los mapas sintéticos con los de la edición')
ui.pagemap=nil
assert(not Pagination.enable(ui))
ui.doc_settings.readSetting=function(_,key) if key=='todo_estimated_pages' then return 1088 end end
ui.pagemap={has_pagemap=true,chars_per_synthetic_page=2100,
    getCurrentPageLabel=function() return '7' end,
    getLastPageLabel=function() return '1088' end,
    getXPointerPageLabel=function() return '6' end}
local page,total,unit=Pagination.current(ui)
assert(page=='7' and total==1088 and unit=='estimated_page',
    'La estimación aprobada conserva su unidad y no se confunde con páginas editoriales')
assert(Pagination.enable(ui))
local quote,quote_unit=Pagination.quote(ui,{pos0='/p[5]'})
assert(quote=='6' and quote_unit=='estimated_page')
ui.doc_settings.readSetting=function() return nil end
assert(Pagination.current(ui)==nil,'Otros mapas sintéticos no se activan por accidente')
local frankenstein={document=document,pagemap={},doc_props={
    title='Frankenstein',authors='Mary Wollstonecraft Shelley'},doc_settings={
    readSetting=function(_,key) return saved[key] end,
    saveSetting=function(_,key,value) saved[key]=value end}}
document.info={}
saved.partial_md5_checksum=string.rep('f',32)
assert(not Pagination.prepare(frankenstein),'Otra edición conserva su paginación')
saved.partial_md5_checksum='13c6ef2271fc12c14e7e0a64e971c03e'
assert(Pagination.prepare(frankenstein),'Frankenstein usa páginas fijas en lugar de pantallas')
assert(Pagination.enable(frankenstein) and chars==1500 and saved.todo_estimated_pages==67)
assert(select(2,Pagination.selected(frankenstein))=='estimated_page')
assert(not Pagination.prepare(frankenstein),'Se reutiliza el mapa fijo que ya se guardó')

local epubSettings={partial_md5_checksum='0bbf91db00a9fd0b729eea6e749d8083'}
local epub={document=document,pagemap={},doc_props={title='Frankenstein',authors='Mary Shelley'},
    doc_settings={readSetting=function(_,key) return epubSettings[key] end,
        saveSetting=function(_,key,value) epubSettings[key]=value end}}
assert(Pagination.prepare(epub),'El EPUB de Austral también usa páginas')
assert(Pagination.enable(epub) and epubSettings.todo_estimated_pages==304 and #document:getPageMap()==304)
assert(select(2,Pagination.selected(epub))=='estimated_page')

local horus_settings={partial_md5_checksum='e0ccb8b6a7f49aed39bdfb93605099ee'}
local doc_horus={info={},buildSyntheticPageMap=document.buildSyntheticPageMap,
    getPageMap=function() local result={}; for i=1,math.ceil(100200/chars) do result[i]={} end; return result end}
local horus={document=doc_horus,pagemap={has_pagemap=true,has_pagemap_document_provided=true},
    doc_props={title='Horus, señor de la guerra',authors='Dan Abnett'},doc_settings={
    readSetting=function(_,key) return horus_settings[key] end,
    saveSetting=function(_,key,value) horus_settings[key]=value end}}
chars=313
assert(Pagination.prepare(horus),'Cambiar el mapa calculado anterior de Horus')
assert(horus_settings.todo_estimated_pages==352 and #doc_horus:getPageMap()==352)
assert(select(2,Pagination.selected(horus))=='estimated_page')
assert(not Pagination.prepare(horus),'No recalcular un mapa de 352 páginas ya activo')
horus_settings.partial_md5_checksum=string.rep('f',32)
horus.pagemap.chars_per_synthetic_page=nil
assert(not Pagination.prepare(horus),'Conservar un mapa incorporado en otra edición de Horus')

local panza_settings={}
local panza={document=doc_horus,pagemap={},doc_props={title='Panza de burro',authors='Andrea Abreu'},doc_settings={
    readSetting=function(_,key) return panza_settings[key] end,
    saveSetting=function(_,key,value) panza_settings[key]=value end}}
assert(Pagination.prepare(panza),'Panza de burro usa la referencia de 176 páginas de Barrett')
assert(panza_settings.todo_estimated_pages==176 and #doc_horus:getPageMap()==176)
assert(select(2,Pagination.selected(panza))=='estimated_page')
print('Paginación: mapas de la edición y estimaciones autorizadas, sin cambiar posiciones')
