-- Pandoc filter used for PDFs only: keeps Typst from cutting or refusing real documents.

local header = [[
// By default a table longer than a page loses its last rows.
#show figure.where(kind: table): set block(breakable: true)
// Beyond 7 columns the words overlap at full size.
#show table: it => { set text(size: 1em * calc.min(1, 7 / it.columns.len())); it }
]]

-- Typst stops at the first picture it cannot read, such as Word's EMF.
local readable = {
  ['image/png'] = true,
  ['image/jpeg'] = true,
  ['image/gif'] = true,
  ['image/webp'] = true,
  ['image/svg+xml'] = true,
}

function Pandoc(doc)
  doc = pandoc.mediabag.fill(doc)
  doc.meta['header-includes'] = pandoc.RawBlock('typst', header)

  local ids = {}
  local function count(el)
    ids[el.identifier] = (ids[el.identifier] or 0) + 1
  end
  -- Pandoc writes no Typst label for the other elements.
  doc:walk { Header = count, Div = count, Span = count, Figure = count, Table = count }

  return doc:walk {
    -- "@name" is a mention, not a reference to a bibliography.
    Cite = function(cite) return cite.content end,
    -- Typst also stops at a link whose target is missing or ambiguous.
    Link = function(link)
      local id = link.target:match('^#(.*)')
      if id and (id == '' or ids[id] ~= 1) then
        return link.content
      end
    end,
    Image = function(image)
      local mime = pandoc.mediabag.lookup(image.src)
      if mime and not readable[mime] then
        local alt = pandoc.utils.stringify(image.caption)
        return pandoc.Str('[' .. (alt ~= '' and alt or image.src) .. ']')
      end
    end,
  }
end
