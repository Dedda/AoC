with Ada.Text_IO; use Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Helpers;
with Year2015;
with Ada.Strings.Fixed; use Ada.Strings.Fixed;

procedure AoC is
   type Year_Index is range 1..1;
   type Year_Array is array (Year_Index) of Helpers.Year;
   Years : Year_Array;
   Year : Helpers.Year;
   Day : Helpers.Day;
begin
   Years := (
      1 => Year2015.Get_Year
   );
   Put_Line ("  Advent of Code");
   Put_Line ("==================");
   for Index in Year_Index loop
      Year := Years(Index);
      Put ("Year ");
      Put (Year.Number'Image);
      Put_Line (":");
      for Day_Number in Year.Days.First_Index..Year.Days.Last_Index loop
         Day := Year.Days(Day_Number);
         Put ("Day ");
         Put (Day_Number'Image);
         Put (": Part 1: ");
         Put (Tail(Source => To_String(Day.Part_1.all), Count => 12, Pad => ' '));
         Put ("  Part 2: ");
         Put_Line (Tail(Source => To_String(Day.Part_2.all), Count => 12, Pad => ' '));
      end loop;
   end loop;
end AoC;
