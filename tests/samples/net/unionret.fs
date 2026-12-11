type Shape =
    | Circle of int
    | Rect of int * int

let make n =
    if n > 2 then Rect (n, n + 1)
    else Circle n

let area s =
    match s with
    | Circle r -> 3 * r * r
    | Rect (w, h) -> w * h

[<EntryPoint>]
let main argv =
    let a = make 1
    let b = make 3
    printfn "%d %d" (area a) (area b)
    let name = "Hello, F#"
    printfn "%d %s %s" (String.length name) (name.ToUpper()) (name.Substring(0, 5))
    printfn "%b %s" (name.Contains("F#")) (String.replicate 3 "ab")
    0
