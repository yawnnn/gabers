#!/bin/bash

FILE1="out.log"
FILE2="../mooneye-gb/core/out.log"

result=$(cmp -l "$FILE1" "$FILE2" 2>&1 | head -1)
if [[ -z "$result" ]]; then 
    exit 0 # no difference
fi

byte_pos=$(echo "$result" | awk '{print $1}')
line_num=$(head -c "$byte_pos" "$FILE1" | wc -l)
((line_num++))

line1=$(sed -n "${line_num}p" "$FILE1")
line2=$(sed -n "${line_num}p" "$FILE2")

RED='\033[31m'
GREEN='\033[32m'
RED_BG='\033[41;97m'
GREEN_BG='\033[42;97m'
RESET='\033[0m'

color_diff() {
    local s1="$1"
    local s2="$2"
    local color="$3"
    local bg="$4"
    local len1=${#s1}
    local len2=${#s2}
    local max=$((len1 > len2 ? len1 : len2))
    local out=""
    
    for ((i=0; i<max; i++)); do
        c1="${s1:i:1}"
        c2="${s2:i:1}"
        if [[ "$c1" != "$c2" ]]; then
            out+="${bg}${c1}${RESET}"
        else
            out+="${color}${c1}${RESET}"
        fi
    done
    echo -e "$out"
}

echo -e "Line \033[1;33m$line_num\033[0m:"

# context
ctx_start=$((line_num - 2))
if [[ $ctx_start -lt 1 ]]; then ctx_start=1; fi
for ((i=ctx_start; i<line_num; i++)); do
    echo -e "\033[90m$(sed -n "${i}p" "$FILE1")\033[0m"
done

color_diff "$line1" "$line2" "$RED" "$RED_BG"
color_diff "$line2" "$line1" "$GREEN" "$GREEN_BG"
