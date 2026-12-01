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
