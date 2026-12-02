local Lore=dofile('kindle/todo.koplugin/lore.lua')
local horus={id='horus',name='Lore · Horus',titles={'Horus, señor de la guerra'}}
local otro={id='otro',name='Lore · Otro',titles={'La otra novela'}}
local instance=setmetatable({state={books={horus,otro}}},{__index=Lore})
local dictionary={
    stardictLookup=function(_,word,names) return word,names end,
    startSdcv=function(_,word)
        if word then
            return {{dict=horus.name,word=word,definition='<p>Ficha de ' .. word .. '</p>'}}
        end
        return {
            {dict=horus.name,definition='<p>Relaciones: <a href="bword://Destino">Destino</a></p>'},
            {dict='Castellano',definition='<p>Definición</p>'},
        }
    end,
    onHtmlDictionaryLinkTapped=function(_,_,link) return link.uri end,
}
local ui={dictionary=dictionary,document={file='/documents/Horus, senor de la guerra - Dan Abnett (103).epub'}}
local quickLookup={
    buildButtonLayout=function()
        return {{{id='prev_dict'},{id='highlight'},{id='next_dict'}},
                {{id='wikipedia'},{id='search'},{id='close'}}}
    end,
    addQueryWordToResult=function(window) window.definition=window.definition .. ' (consulta)' end,
    changeDictionary=function(window,index)
        window.dict_index=index
        window.definition=window.results[index].definition
        if index==1 then window:addQueryWordToResult() end
    end,
    onClose=function(window) window.closed=true end,
    onHoldClose=function(window) window:onClose(); window.closed_all=true end,
    init=function(window)
        window.temp_large_window=false
        window:changeDictionary(1,true)
        window.buttons=window:buildButtonLayout()
        window.dict_title={right_button={callback=function() window:onClose() end}}
        window.button_table={getButtonById=function(_,id)
            for _,button in ipairs(window.buttons[1]) do
                if button.id==id then return button end
            end
        end}
        for _,button in ipairs(window.buttons[1]) do
            button.enableDisable=function(item,enabled) item.enabled=enabled end
        end
    end,
}
package.loaded['ui/widget/dictquicklookup']=quickLookup
package.loaded['ui/trapper']={wrap=function(_,run) run() end}
instance:attach(ui)
local word, names=dictionary:stardictLookup('Loken',{otro.name,'Castellano',horus.name})
assert(word=='Loken' and #names==2 and names[1]==horus.name and names[2]=='Castellano')
local _, first_sync=dictionary:stardictLookup('Loken',{})
assert(#first_sync==1 and first_sync[1]==horus.name)
ui.document.file='/documents/otro.epub'
local _, outside=dictionary:stardictLookup('Loken',{horus.name,'Castellano'})
assert(#outside==1 and outside[1]=='Castellano')
local _, alone=dictionary:stardictLookup('Loken',{horus.name})
assert(#alone==0)

Lore.adaptLookup(quickLookup)
local function lookup(name, word, definition, is_wiki)
    local window=setmetatable({ui=ui,is_wiki=is_wiki,word=word,
        html_dictionary_link_tapped_callback=function() end,
        results={{dict=name,word=word,definition=definition}}},{__index=quickLookup})
    window:init()
    return window
end
local lore=lookup(horus.name,'iteradores&#x20;','\nIteradores&#x20;\n\nTipo: organización')
assert(lore.definition=='Tipo: organización' and lore.temp_large_window)
assert(lore.results[1].word=='iteradores')
assert(#lore.buttons==1 and lore.buttons[1][2].text=='Salir')
local alias=lookup(horus.name,'Loken','Garviel Loken\n\nTipo: personaje')
assert(alias.definition=='Garviel Loken\n\nTipo: personaje')
local standard=lookup('Castellano','casa','Casa\n\nEdificio.')
assert(not standard.temp_large_window and #standard.buttons==2)
assert(standard.definition=='Casa\n\nEdificio. (consulta)')
local wiki=lookup(horus.name,'casa','Casa\n\nEdificio.',true)
assert(not wiki.temp_large_window and #wiki.buttons==2)

local results=dictionary:startSdcv()
assert(results[1].todo_lore_html==results[1].definition and not results[2].todo_lore_html)
results[1].definition='Relaciones: Destino' -- La caché todavía anuncia el formato de texto.
local refreshed=setmetatable({ui=ui,results=results},{__index=quickLookup})
refreshed:init()
assert(refreshed.definition:find('href="bword://Destino"',1,true))
assert(results[1].is_html)
local encoded={uri='bword://%C3%89lia%20Mayor'}
assert(dictionary:onHtmlDictionaryLinkTapped(horus.name,encoded)=='bword://Élia Mayor')
assert(dictionary:onHtmlDictionaryLinkTapped('Castellano',encoded)==encoded.uri)

local history=lookup(horus.name,'Iteradores','Tipo: organización')
local back,exit,forward=unpack(history.buttons[1])
assert(not back.enabled and not forward.enabled)
history.html_dictionary_link_tapped_callback(horus.name,encoded)
assert(history.results[1].word=='Élia Mayor' and back.enabled and not forward.enabled)
history.html_dictionary_link_tapped_callback(horus.name,{uri='bword://Tercer%20destino'})
assert(history.results[1].word=='Tercer destino')
back.callback()
assert(history.results[1].word=='Élia Mayor' and back.enabled and forward.enabled)
back.callback()
assert(history.results[1].word=='Iteradores' and not back.enabled and forward.enabled)
forward.callback()
forward.callback()
assert(history.results[1].word=='Tercer destino' and back.enabled and not forward.enabled)
back.callback()
history.html_dictionary_link_tapped_callback(horus.name,{uri='bword://Otro%20destino'})
assert(history.results[1].word=='Otro destino' and not forward.enabled)
exit.callback()
assert(history.closed_all)
alias.html_dictionary_link_tapped_callback(horus.name,encoded)
alias.dict_title.right_button.callback()
assert(alias.closed_all)
