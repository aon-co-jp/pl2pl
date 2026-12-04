open Giraffe

let app =
    choose [
        GET >=> route "/fs/ping" >=> text "pong"
    ]
