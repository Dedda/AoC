with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Helpers;

package Year2015 is
   
   function Get_Year return Helpers.Year;

private

   function Day1_1 return Unbounded_String;
   function Day1_2 return Unbounded_String;
   function Day2_1 return Unbounded_String;
   function Day2_2 return Unbounded_String;
   function Day3_1 return Unbounded_String;
   function Day3_2 return Unbounded_String;
   function Day4_1 return Unbounded_String;
   function Day4_2 return Unbounded_String;
end Year2015;
