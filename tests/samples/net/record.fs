type Point = { X: int; Y: int }

let dist2 (p: Point) = p.X * p.X + p.Y * p.Y

let shift (p: Point) (d: int) = { p with X = p.X + d }

[<EntryPoint>]
let main argv =
    let a = { X = 3; Y = 4 }
    printfn "a=%d,%d d2=%d" a.X a.Y (dist2 a)
    let b = shift a 2
    printfn "b=%d,%d" b.X b.Y
    if a = { X = 3; Y = 4 } then
        printfn "eq"
    0
