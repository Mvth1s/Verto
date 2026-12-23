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
  doc:walk {
    Header = count, Div = count, Span = count, Figure = count, Table = count,
    CodeBlock = count, Code = count, Image = count, Link = count,
  }

  return doc:walk {
    -- "@name" is a mention, not a reference to a bibliography.
    Cite = function(cite) return cite.content end,
    -- Typst also stops at a link whose target is missing or ambiguous.
    Link = function(link)
      if link.target:sub(1, 1) == '#' and ids[link.target:sub(2)] ~= 1 then
        return link.content
      end
    end,
    Image = function(image)
      local mime = pandoc.mediabag.lookup(image.src)
      if mime and not readable[mime] then
        return pandoc.Str('[' .. image.src .. ']')
      end
    end,
  }
end
