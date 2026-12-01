module Geom where

import Data.List.Split

data Box = Box Int Int Int

readBox :: String -> Box
readBox line = Box a b c
    where
        [a, b, c] = map read $ splitOn "x" line -- Ignore wrong input for now

sides :: Box -> [Int]
sides (Box a b c) = [a, b, c]

areas :: Box -> [Int]
areas (Box a b c) = [a * b, a * c, b * c]

data Direction2D = D2Up | D2Down | D2Left | D2Right
    deriving (Eq, Show)

readDirection2D :: Char -> Direction2D
readDirection2D c
    | c == '^' = D2Up
    | c == 'v' = D2Down
    | c == '<' = D2Left
    | c == '>' = D2Right

data Point2D = Point2D Int Int
    deriving (Ord, Eq, Show)

move2d :: Direction2D -> Point2D -> Point2D
move2d dir (Point2D x y)
    | dir == D2Up       = Point2D x     (y-1)
    | dir == D2Down     = Point2D x     (y+1)
    | dir == D2Left     = Point2D (x-1) y
    | dir == D2Right    = Point2D (x+1) y