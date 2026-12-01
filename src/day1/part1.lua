local function load_table()
    local file = io.open("input", "r")
    local table = {}
    for line in file:lines() do
        table[#table + 1] = line
    end
    file:close()
    return table
end

local function shallow_copy_table(input, out)
    for i = 1, #input do
        table.insert(out, input[i])
    end
end

local function take_top(input, n)
    local result = {}
    local sorted = {}
    shallow_copy_table(input, sorted)
    for i = 1, n do
        result[i] = sorted[i]
    end
    return result
end

local function find_frequencies(input)
    local frequencies = {}
    for i = 1, #input do
        if frequencies[input[i]] ~= nil then
            frequencies[input[i]] = frequencies[input[i]] + 1
        else
            frequencies[input[i]] = 1
        end
    end

    return frequencies
end

local function find_top_occurences(input, n)
    local frequencies = find_frequencies(input)
    local frequency_pairs = {}
    for i, v in pairs(frequencies) do
        table.insert(frequency_pairs, {i, v})
    end

    table.sort(frequency_pairs, function (a, b)
        return b[2] < a[2]
    end)
    local top = take_top(frequency_pairs, n)
    return top
end

local function find_bottom_occurences(input, n)
    local frequencies = find_frequencies(input)
    local frequency_pairs = {}
    for i,v in pairs(frequencies) do
        table.insert(frequency_pairs, {i, v})
    end
    table.sort(frequency_pairs, function(a, b)
        return b[2] > a[2]
    end)
    local bottom = take_top(frequency_pairs, n)
    return bottom
end

-- Entry point
local problem = load_table()
local top3 = find_top_occurences(problem, 3)
print("product of top 3:", top3[1][1] * top3[2][1] * top3[3][1])

local bottom3 = find_bottom_occurences(problem, 3)
print("product of bottom 3:", bottom3[1][1] * bottom3[2][1] * bottom3[3][1])
