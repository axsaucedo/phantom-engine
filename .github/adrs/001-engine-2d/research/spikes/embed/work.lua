nodes = {}
for i = 0, N - 1 do nodes[i + 1] = { type = "circle", id = "n" .. i, x = 0, y = 0, r = 5, fill = "#ff5e87" } end
local cos, sin, fmt, concat = math.cos, math.sin, string.format, table.concat
function step(t) for i = 1, N do local a = (i - 1) * 0.1 + t; nodes[i].x = 800 + cos(a) * i * 0.5; nodes[i].y = 500 + sin(a) * i * 0.5 end end
local function json(v)
  local k = type(v)
  if k == "table" then local o = {}
    if v[1] ~= nil then for i = 1, #v do o[i] = json(v[i]) end return "[" .. concat(o, ",") .. "]" end
    for a, b in pairs(v) do o[#o + 1] = '"' .. a .. '":' .. json(b) end return "{" .. concat(o, ",") .. "}"
  elseif k == "string" then return '"' .. v:gsub('["\\]', "\\%0") .. '"' elseif k == "number" then return fmt("%.14g", v) else return tostring(v) end
end
function frame(t) step(t); return json({ children = nodes }) end
