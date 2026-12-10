type Shape =
    | Circle of int
    | Rect of int * int
    | Empty

let area s =
    match s with
    | Circle r -> 3 * r * r
    | Rect (w, h) -> w * h
    | Empty -> 0

let describe s =
    match s with
    | Circle r -> printfn "circle %d" r
    | Rect (w, h) when w = h -> printfn "square %d" w
    | Rect (w, h) -> printfn "rect %d %d" w h
    | Empty -> printfn "empty"

[<EntryPoint>]
let main argv =
    let a = Circle 2
    let b = Rect (3, 4)
    let c = Rect (5, 5)
    describe a
    describe b
    describe c
    describe Empty
    printfn "total=%d" (area a + area b + area c + area Empty)
    0
