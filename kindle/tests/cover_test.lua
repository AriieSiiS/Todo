local Cover=dofile('kindle/todo.koplugin/cover.lua')
package.loaded['libs/libkoreader-lfs']={attributes=function() return 'file' end}
package.loaded['ui/widget/imagewidget']={new=function(_,value) return value end}
for _,size in ipairs({{600,900},{900,600},{536,724}}) do
    local image={getWidth=function() return size[1] end,getHeight=function() return size[2] end}
    local ui={document={file='/libros/Actual.epub'},
        bookinfo={getCoverImage=function() return image end}}
    local sleep=Cover.create(ui,1072,1448,true)
    local factor=sleep.scale_factor
    assert(factor>0 and size[1]*factor>=1072-1e-6 and size[2]*factor>=1448-1e-6,
        'La portada del reposo cubre ambos ejes, sin franjas')
    assert(math.abs(size[1]*factor-1072)<1e-6 or math.abs(size[2]*factor-1448)<1e-6,
        'Se usa la ampliación mínima que llena la pantalla, conservando las proporciones')
    assert(sleep.width==1072 and sleep.height==1448 and sleep.image==image
        and sleep.image_disposable and sleep.original_in_nightmode,
        'Se conserva el área de recorte, la imagen y su liberación nativa')
    local home=Cover.create(ui,1072,1366)
    assert(home.scale_factor==0,'La portada interactiva conserva su encaje habitual')
end
print('Portada: reposo sin franjas, proporciones y encaje interactivo verificados')
