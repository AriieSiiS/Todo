-- Títulos de la copia de Horus que ya está vinculada en Todo. Su EPUB se conserva
-- porque KOReader vuelve a calcular su huella al abrirlo y la usa para el historial.
local Chapters={}
local parts={
    ['primera parte']={number='I',titles={
        'Sangre derramada por un malentendido / Nuestros hermanos que se hallan en la ignorancia / La muerte del Emperador',
        'Un encuentro con los invisibles / A los pies del Trono Dorado / Lupercal',
        'Reivindicación / Entre los rememoradores / Ascendido a ser uno de los cuatro',
        'Convocada / De nombre Ezekyle / Una mano ganadora',
        'Péeter Egon Momus / Lectio Divinitatus / Descontento',
        'Consejo / Una buena respuesta a una pregunta / Dos dioses en una habitación',
        'Juramentos de combate / Keeler hace una pictografía / Tácticas de intimidación',
        'Guerra unilateral / Sindermann sobre hierba y arena / Jubal',
        'Lo inconcebible / Espíritus de las cabezas susurrantes / Mentes compatibles',
        'El señor de la guerra y su hijo / Sin importar la ferocidad o inventiva del enemigo / Desmentido oficial',
    }},
    ['segunda parte']={number='II',titles={
        'Aborrecimiento y amor / Este mundo es muerte / Un ansia de gloria',
        'La naturaleza del enemigo / Un rastro / La finalidad de los árboles',
        'Durante la travesía / Mala poesía / Secretos',
        'La tala de los árboles de muerte / Industria megarácnida / Me alegro de verte',
        'Formalidades informales / La reprimenda de los perros de la guerra / No sé decirte',
        'Instrumento elegido / Pictografías excepcionales / El Emperador protege',
        'Señor de los ángeles / La hermandad en el país de las arañas / Prohibición',
    }},
    ['tercera parte']={number='III',titles={
        'No cometas ningún error / Primos muy lejanos / Otros modos',
        'Enviados y delegaciones / Xenobia / Sala de artefactos',
        'Punto muerto / Iluminación / El lobo y la luna',
        'Últimos disparos / Los Hijos de Horus / Anatam',
    }},
}
local numbers={uno=1,dos=2,tres=3,cuatro=4,cinco=5,seis=6,siete=7,ocho=8,nueve=9,diez=10}

function Chapters.title(toc,position,document)
    if document=='e0ccb8b6a7f49aed39bdfb93605099ee' and toc.getTocIndexByPage then
        local index=toc:getTocIndexByPage(position)
        local entry=index and toc.toc[index]
        local number=entry and entry.depth==2 and numbers[entry.title:lower()]
        if number then
            while index>1 and toc.toc[index].depth>1 do index=index-1 end
            local part=parts[toc.toc[index].title:lower()]
            if part and part.titles[number] then
                return ('Parte %s · Capítulo %d · %s'):format(part.number,number,part.titles[number])
            end
        end
    end
    return toc:getTocTitleByPage(position)
end

return Chapters
