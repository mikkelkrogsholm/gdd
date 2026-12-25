BEGIN { FS = "[|]" }
{
    sub(/\r$/, "")
    if (NF != 2) next
    for (i=1; i<=2; i++) {
        sub(/^[ \t]+/, "", $i)
        sub(/[ \t]+$/, "", $i)
    }
    s = toupper($1)
    if (s !~ /^[A-Z][A-Z][A-Z]?$/ || $2 !~ /^[0-9][0-9][0-9][0-9]$/) next
    h = substr($2,1,2) + 0
    m = substr($2,3,2) + 0
    if (h >= 24 || m >= 60) next
    t = 60*h + m
    if (t < 240) t += 1440
    if (s == prev && t == time0) next
    print s, t
    prev = s
    time0 = t
}
