-- Usa las etiquetas del documento; los mapas sintéticos no son páginas impresas.
local Pagination={}
local estimates={
    ['Eisenhorn Omnibus']={author='Dan Abnett',pages=1088},
    ['Hábitos atómicos']={author='James Clear',pages=336},
    ['La mascarada del carnicero']={author='Matt Dinniman',pages=744},
    ['Proyecto Hail Mary']={author='Andy Weir',pages=544},
    ['Horus, señor de la guerra']={author='Dan Abnett',pages=352,
        replace_map_for='e0ccb8b6a7f49aed39bdfb93605099ee'},
    ['Falsos dioses']={author='Graham McNeill',pages=352},
    ['Panza de burro']={author='Andrea Abreu',pages=176},
    ['Frankenstein']={editions={
        ['13c6ef2271fc12c14e7e0a64e971c03e']={author='Mary Wollstonecraft Shelley',chars=1500},
        ['0bbf91db00a9fd0b729eea6e749d8083']={author='Mary Shelley',pages=304},
    }},
}

function Pagination.calibrate(document,target)
    local lo,hi,best,error_size=16,65536,nil,math.huge
    while lo<=hi do
        local chars=math.floor((lo+hi)/2)
        document:buildSyntheticPageMap(chars)
        local count=#document:getPageMap()
        local difference=math.abs(count-target)
        if difference<error_size then best,error_size=chars,difference end
        if count==target then return chars,count end
        if count>target then lo=chars+1 else hi=chars-1 end
    end
    document:buildSyntheticPageMap(best)
    return best,#document:getPageMap()
end

function Pagination.prepare(ui)
    local map,document=ui.pagemap,ui.document
    if not map or not document or document.info.has_pages then return false end
    local props=ui.doc_props or {}
    local profile=estimates[props.title]
    local checksum=ui.doc_settings:readSetting('partial_md5_checksum')
    if profile and profile.editions then profile=profile.editions[checksum] end
    if not profile or props.authors~=profile.author then return false end
    local replace_map=checksum and profile.replace_map_for==checksum
    if Pagination.publisher(ui) and not replace_map then return false end
    local selected,unit=Pagination.selected(ui)
    if selected and unit~='page' then
        local target=ui.doc_settings:readSetting('todo_estimated_pages')
        if target==(profile.pages or target) and #document:getPageMap()==target then return false end
    end
    local chars,count
    if profile.chars then
        chars=profile.chars
        document:buildSyntheticPageMap(chars)
        count=#document:getPageMap()
    else
        chars,count=Pagination.calibrate(document,profile.pages)
    end
    if count==0 then return false end
    map.has_pagemap=true; map.chars_per_synthetic_page=chars; map.page_labels_cache=nil
    ui.doc_settings:saveSetting('todo_estimated_pages',profile.pages or count)
    ui.doc_settings:saveSetting('pagemap_chars_per_synthetic_page',chars)
    ui.doc_settings:saveSetting('pagemap_doc_pages',count)
    return true
end
function Pagination.publisher(ui)
    local map=ui.pagemap
    return map and map.has_pagemap and map.has_pagemap_document_provided
        and not map.chars_per_synthetic_page and map or nil
end
function Pagination.selected(ui)
    if not ui then return end
    local map=Pagination.publisher(ui)
    if map then return map,'page' end
    map=ui.pagemap
    local settings=ui.doc_settings
    local target=settings and settings.readSetting and settings:readSetting('todo_estimated_pages')
    if type(target)=='number' and target>0 and map and map.has_pagemap and map.chars_per_synthetic_page then
        return map,'estimated_page'
    end
end
function Pagination.enable(ui)
    local map=Pagination.selected(ui)
    if not map or map.use_page_labels then return false end
    map.use_page_labels=true
    map.page_labels_cache=nil
    ui.doc_settings:saveSetting('pagemap_use_page_labels',true)
    return true
end
function Pagination.current(ui)
    local map,unit=Pagination.selected(ui)
    if not map then return end
    local ok,label,last=pcall(function()
        return map:getCurrentPageLabel(true),map:getLastPageLabel(true)
    end)
    if ok and type(label)=='string' and label~='' then
        return label,tonumber(last) or 0,unit
    end
end
function Pagination.quote(ui,item)
    local map,unit=Pagination.selected(ui)
    local xp=item.pos0 or item.page
    if not map or type(xp)~='string' then return end
    local ok,label=pcall(map.getXPointerPageLabel,map,xp,true)
    if ok and type(label)=='string' and label~='' then return label,unit end
end
return Pagination
