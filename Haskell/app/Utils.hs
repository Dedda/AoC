module Utils where

import Data.Char (isSpace)

headDefault :: a -> [a] -> a
headDefault d [] = d
headDefault _ (h:_) = h

firstLine :: String -> String
firstLine = headDefault "" .  lines

trim :: String -> String
trim = f . f
   where f = reverse . dropWhile isSpace