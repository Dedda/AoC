module Utils where

headDefault :: a -> [a] -> a
headDefault d [] = d
headDefault _ (h:_) = h

firstLine :: String -> String
firstLine = headDefault "" .  lines
