type Pos = { X: int; Y: int }
type Ship = { Name: string; At: Pos; Hp: int }

[<EntryPoint>]
let main argv =
    let s = { Name = "kaze"; At = { X = 1; Y = 2 }; Hp = 10 }
    let t = { s with At.X = 5; Hp = 7 }
    let u = { t with At.X = 9; At.Y = 8 }
    printfn "%s %d %d %d" t.Name t.At.X t.At.Y t.Hp
    printfn "%s %d %d %d" u.Name u.At.X u.At.Y u.Hp
    printfn "%d %d" s.At.X s.At.Y
    0
