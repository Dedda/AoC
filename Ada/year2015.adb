with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO; use Ada.Text_IO;
with Geom;
with Year2015.Day2;

package body Year2015 is

   function Get_Year return Helpers.Year is
      Days : Helpers.Year_Container.Vector;
      This_Year : Helpers.Year;
   begin      
      Days.Append((
         Part_1 => Day1_1'Access, 
         Part_2 => Day1_2'Access
      ));
      Days.Append((
         Part_1 => Day2_1'Access, 
         Part_2 => Day2_2'Access
      ));
      This_Year := (
         Number => 2015,
         Days => Days
      );
      return This_Year;
   end Get_Year;

   function Day1_1 return Unbounded_String is
      F : File_Type;
      Line : String (1 .. 10000);
      Length : Integer;
      Accumulator : Integer := 0;
   begin
      Open (F, In_File, "../input/2015/01.txt");
      Get_Line (F, Line, Length);
      Close (F);
      for Index in 1..Length loop
         case Line (Index) is
            when '(' => Accumulator := Accumulator + 1;
            when ')' => Accumulator := Accumulator - 1;
            when others => null;
         end case;
      end loop;
      return To_Unbounded_String(Accumulator'Image);
   end Day1_1;

   function Day1_2 return Unbounded_String is
      F : File_Type;
      Line : String (1 .. 10000);
      Length : Integer;
      Accumulator : Integer := 0;
   begin
      Open (F, In_File, "../input/2015/01.txt");
      Get_Line (F, Line, Length);
      Close (F);
      for Index in 1..Length loop
         case Line (Index) is
            when '(' => Accumulator := Accumulator + 1;
            when ')' => Accumulator := Accumulator - 1;
            when others => null;
         end case;
         if Accumulator = -1 then
            return To_Unbounded_String(Index'Image);
         end if;
      end loop;
      return To_Unbounded_String("-");
   end Day1_2;

   function Day2_1 return Unbounded_String is
      Input : Year2015.Day2.Day2_Input.Vector;
      Counter : Integer := 0;
   begin
      Input := Year2015.Day2.Read_Input;
      for I in Input.First_Index..Input.Last_Index loop
         declare
            Point : Geom.Point_3D := Input (I);
         begin
            Counter := Counter + Point.X * Point.Y * 2;
            Counter := Counter + Point.X * Point.Z * 2;
            Counter := Counter + Point.Y * Point.Z * 2;
            Counter := Counter + Point.X * Point.Y;
         end;
      end loop;
      return To_Unbounded_String (Counter'Image);
   end Day2_1;

   function Day2_2 return Unbounded_String is
      Input : Year2015.Day2.Day2_Input.Vector;
      Counter : Integer := 0;
   begin
      Input := Year2015.Day2.Read_Input;
      for I in Input.First_Index..Input.Last_Index loop
         declare
            Point : Geom.Point_3D := Input (I);
         begin
            Counter := Counter + Point.X * 2;
            Counter := Counter + Point.Y * 2;
            Counter := Counter + Point.X * Point.Y * Point.Z;
            null;
         end;
      end loop;
      return To_Unbounded_String (Counter'Image);
   end Day2_2;

end Year2015;
