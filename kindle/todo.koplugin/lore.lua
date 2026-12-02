local Lore={}
local extensions={'ifo','idx','dict'}
local empty={books={}}

local function revision(value)
    return type(value)=='string' and #value==64 and value:match('^[0-9a-f]+$')
end

local function bookId(value)
    return type(value)=='string' and #value<=48 and value:match('^[a-z0-9][a-z0-9%-]*$')
end

function Lore.open(root, dict, storage)
    local lfs=require('libs/libkoreader-lfs')
    local self=setmetatable({dict=dict, work=root .. '/todo-lore', storage=storage,
        lfs=lfs, util=require('util'), ffi=require('ffi/util')}, {__index=Lore})
    self.index=self.work .. '/catalog.json'
    local loaded, state=pcall(storage.load,self.index,empty)
    self.state=loaded and state or empty
    self.complete=true
    for _,book in ipairs(self.state.books or {}) do
        if bookId(book.id) then
            local path=self:path(book.id)
            if not lfs.attributes(path,'mode') then
                os.rename(self.work .. '/' .. book.id .. '.before',path)
            end
            if not self:installed(book) then self.complete=false end
        end
    end
    return self
end

function Lore:path(id)
    return self.dict .. '/todo-lore-' .. id
end

function Lore:installed(book)
    local path=self:path(book.id)
    if self.util.readFromFile(path .. '/revision')~=book.revision then return false end
    for _,ext in ipairs(extensions) do
        if (self.lfs.attributes(path .. '/lore.' .. ext,'size') or 0)<=0 then return false end
    end
    return true
end

function Lore:requestPath()
    local path='/v1/kindle/lore'
    if self.complete and revision(self.state.revision) then
        return path .. '?revision=' .. self.state.revision
    end
    return path
end

function Lore:write(path, content)
    local file=assert(io.open(path,'wb'))
    local ok,err=pcall(function()
        assert(file:write(content))
        assert(file:flush())
        self.ffi.fsyncOpenedFile(file)
    end)
    assert(file:close())
    assert(ok,err)
end

function Lore:publish(book)
    if self:installed(book) then return end
    local fresh=self.work .. '/' .. book.id .. '.new'
    local previous=self.work .. '/' .. book.id .. '.before'
    local destination=self:path(book.id)
    if self.lfs.attributes(fresh,'mode') then self.ffi.purgeDir(fresh) end
    assert(self.lfs.mkdir(fresh))
    for _,ext in ipairs(extensions) do self:write(fresh .. '/lore.' .. ext,book.files[ext]) end
    self:write(fresh .. '/revision',book.revision)
    self.ffi.fsyncDirectory(fresh .. '/revision')
    local current=self.lfs.attributes(destination,'mode')
    if current then
        -- Solo se reemplazan directorios publicados por esta integración.
        assert(revision(self.util.readFromFile(destination .. '/revision')),
            'Ya existe una carpeta con el nombre del diccionario.')
        if self.lfs.attributes(previous,'mode') then self.ffi.purgeDir(previous) end
        assert(os.rename(destination,previous))
    end
    local installed, err=os.rename(fresh,destination)
    if not installed and current then os.rename(previous,destination) end
    assert(installed,err)
    self.ffi.fsyncDirectory(destination)
    if self.lfs.attributes(previous,'mode') then self.ffi.purgeDir(previous) end
end

function Lore:receive(answer)
    assert(type(answer)=='table' and answer.protocol_version==1 and revision(answer.revision),
        'El catálogo de lore no es válido.')
    if answer.books==nil then
        assert(self.complete and answer.revision==self.state.revision)
        return
    end
    assert(type(answer.books)=='table')
    local new={revision=answer.revision,books={}}
    local found={}
    local decode=#answer.books>0 and require('mime').unb64
    for _,book in ipairs(answer.books) do
        assert(bookId(book.id) and not found[book.id] and revision(book.revision)
            and type(book.name)=='string' and type(book.titles)=='table' and type(book.files)=='table')
        found[book.id]=true
        for _,ext in ipairs(extensions) do
            local bytes=decode(book.files[ext])
            assert(type(bytes)=='string' and #bytes>0)
            book.files[ext]=bytes
        end
        assert(book.files.ifo:match('^StarDict') and
            book.files.ifo:match('\nbookname=([^\n]+)\n')==book.name and
            tonumber(book.files.ifo:match('\nidxfilesize=(%d+)\n'))==#book.files.idx)
        new.books[#new.books+1]={id=book.id,name=book.name,titles=book.titles,revision=book.revision}
    end
    if not self.lfs.attributes(self.work,'mode') then assert(self.lfs.mkdir(self.work)) end
    if not self.lfs.attributes(self.dict,'mode') then assert(self.lfs.mkdir(self.dict)) end
    self.complete=false
    for _,book in ipairs(answer.books) do self:publish(book) end
    for _,book in ipairs(self.state.books or {}) do
        if bookId(book.id) and not found[book.id] and self:installed(book) then
            self.ffi.purgeDir(self:path(book.id))
        end
    end
    self.storage.save(self.index,new)
    self.state=new
    self.complete=true
end

local accents={['á']='a',['é']='e',['í']='i',['ó']='o',['ú']='u',['ü']='u',['ñ']='n',
    ['Á']='a',['É']='e',['Í']='i',['Ó']='o',['Ú']='u',['Ü']='u',['Ñ']='n'}

local function normalized(text)
    return (text or ''):lower():gsub('[\194-\244][\128-\191]+',accents):gsub('[^%w]+',' ')
        :gsub('^ +',''):gsub(' +$','')
end

local function matches(ui, titles)
    if not ui.document then return false end
    local props=ui.doc_props or {}
    local title=normalized(props.title or props.display_title)
    local path=ui.document.file or ''
    local filename=normalized((path:match('[^/]+$') or ''):gsub('%.[^.]+$',''))
    for _,candidate in ipairs(titles) do
        candidate=normalized(candidate)
        if candidate~='' and (title==candidate or filename==candidate or
                filename:sub(1,#candidate+1)==candidate .. ' ') then return true end
    end
    return false
end

local function decodeSpaces(text)
    return text:gsub('&[nN][bB][sS][pP];',' ')
        :gsub('&#0*32;',' '):gsub('&#[xX]0*20;',' '):gsub('&#[xX]0*[aA]0;',' ')
end

local function cleanDefinition(result)
    if type(result.word)=='string' then
        result.word=decodeSpaces(result.word):match('^%s*(.-)%s*$')
    end
    if result.todo_lore_html then
        result.definition=result.todo_lore_html
        result.is_html=true
    end
    if result.is_html then
        if not result.todo_lore_link_style then
            result.css=(result.css or '') .. '\na { text-decoration: underline; }\n'
            result.todo_lore_link_style=true
        end
        return
    end
    if type(result.definition)~='string' then return end
    local definition=decodeSpaces(result.definition):gsub('[ \t]+\n','\n'):gsub('^%s+','')
    local heading, body=definition:match('^([^\n]+)\n\n+(.+)$')
    if heading and normalized(heading)==normalized(result.word) then
        definition=body
    end
    result.definition=definition
end

local function relationTerm(link)
    if type(link.uri)~='string' then return end
    local target=link.uri:match('^bword://(.+)$')
    if not target then return end
    target=target:gsub('%%(%x%x)',function(byte)
        return string.char(tonumber(byte,16))
    end)
    if #target<256 and not target:find('%c') then return target end
end

local function configureHistory(window,lore,dictionary)
    local history={{word=window.word,results=window.results,index=window.dict_index}}
    local position,request=1,0
    local closed=false
    local close=window.onClose
    local follow=window.html_dictionary_link_tapped_callback
    local function exit() return window:onHoldClose() end
    window.todo_lore_exit=exit
    function window:onClose(...)
        closed=true
        return close(self,...)
    end

    local function remember()
        local page=history[position]
        page.index=window.dict_index
        local text=window.text_widget
        page.scroll=text and text.getCurrentRatio and text:getCurrentRatio() or nil
    end

    local function display(page)
        window.word=page.word
        window.results=page.results
        window:changeDictionary(page.index)
        if page.scroll and page.scroll>0 then
            window.text_widget:scrollToRatio(page.scroll)
        end
        window.button_table:getButtonById('todo_lore_back'):enableDisable(position>1)
        window.button_table:getButtonById('todo_lore_forward'):enableDisable(position<#history)
    end

    local function move(step)
        local destination=position+step
        if closed or not history[destination] then return end
        request=request+1 -- Una búsqueda que aún esté en curso ya no pertenece a esta ficha.
        remember()
        position=destination
        display(history[position])
    end

    function window:buildButtonLayout()
        return {{
            {id='todo_lore_back',text='◁◁',enabled=false,callback=function() move(-1) end},
            {id='todo_lore_exit',text='Salir',callback=exit},
            {id='todo_lore_forward',text='▷▷',enabled=false,callback=function() move(1) end},
        }}
    end

    window.html_dictionary_link_tapped_callback=function(name,link)
        if not lore:ownsDictionary(name) then return follow(name,link) end
        local word=relationTerm(link)
        if closed or not word or word==window.word then return end
        request=request+1
        local pending=request
        require('ui/trapper'):wrap(function()
            local results=dictionary:startSdcv(word,{name},false)
            if closed or pending~=request or results.lookup_cancelled then return end
            if not results[1] or results[1].dict~=name or results[1].no_result then
                local InfoMessage=require('ui/widget/infomessage')
                require('ui/uimanager'):show(InfoMessage:new{text='No se encontró la ficha de esta relación.'})
                return
            end
            remember()
            for i=#history,position+1,-1 do history[i]=nil end
            position=position+1
            local page={word=word,results=results,index=1}
            history[position]=page
            display(page)
        end)
    end
end

function Lore:ownsDictionary(name)
    for _,book in ipairs(self.state.books or {}) do
        if book.name==name then return true end
    end
    return false
end

function Lore.adaptLookup(QuickLookup)
    if QuickLookup.todo_lore_adapted then return end
    QuickLookup.todo_lore_adapted=true
    local init=QuickLookup.init
    function QuickLookup:init()
        local dictionary=self.ui and self.ui.dictionary
        local lore=dictionary and dictionary.todo_lore
        if self.is_wiki or not self.results or not lore then return init(self) end
        local function isLoreResult(result)
            return result and not result.no_result and lore:ownsDictionary(result.dict)
        end
        local change=self.changeDictionary
        local add_query=self.addQueryWordToResult
        self.addQueryWordToResult=function(window)
            if not isLoreResult(window.results[window.dict_index]) then
                return add_query(window)
            end
        end
        self.changeDictionary=function(window,index,skip_update)
            local result=window.results[index]
            local managed=isLoreResult(result)
            if managed then cleanDefinition(result) end
            local changed=change(window,index,skip_update)
            if managed and skip_update then
                -- KOReader calcula las medidas después de cargar el primer resultado.
                window.temp_large_window=true
                configureHistory(window,lore,dictionary)
            end
            return changed
        end
        local initialized=init(self)
        if self.todo_lore_exit and self.dict_title.right_button then
            self.dict_title.right_button.callback=self.todo_lore_exit
        end
        return initialized
    end
end

function Lore:attach(ui)
    local dictionary=ui.dictionary
    if not dictionary or not dictionary.stardictLookup or dictionary.todo_lore==self then return end
    Lore.adaptLookup(require('ui/widget/dictquicklookup'))
    local lookup=dictionary.stardictLookup
    dictionary.todo_lore=self
    local search=dictionary.startSdcv
    if search then
        dictionary.startSdcv=function(instance,...)
            local results=search(instance,...)
            for _,result in ipairs(results or {}) do
                -- La caché de KOReader puede seguir indicando texto al actualizar el diccionario.
                if self:ownsDictionary(result.dict) and type(result.definition)=='string'
                        and result.definition:match('^%s*<p>') then
                    result.todo_lore_html=result.definition
                end
            end
            return results
        end
    end
    local follow=dictionary.onHtmlDictionaryLinkTapped
    if follow then
        dictionary.onHtmlDictionaryLinkTapped=function(instance,name,link)
            if self:ownsDictionary(name) then
                local target=relationTerm(link)
                if target then
                    local decoded={}
                    for key,value in pairs(link) do decoded[key]=value end
                    decoded.uri='bword://' .. target
                    return follow(instance,name,decoded)
                end
                return
            end
            return follow(instance,name,link)
        end
    end
    dictionary.stardictLookup=function(instance, word, names, ...)
        local books=self.state.books or {}
        if #books==0 then return lookup(instance,word,names,...) end
        local managed,selected={},{}
        for _,book in ipairs(books) do
            managed[book.name]=true
            if matches(ui,book.titles) and not (instance.doc_disabled_dicts or {})[book.name] then
                selected[#selected+1]=book.name
            end
        end
        for _,name in ipairs(names or {}) do
            if not managed[name] then selected[#selected+1]=name end
        end
        return lookup(instance,word,selected,...)
    end
end

return Lore
