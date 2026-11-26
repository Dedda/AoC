with Ada.Containers.Generic_Array_Sort;
with Ada.Containers.Generic_Sort;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO; use Ada.Text_IO;
with GNAT.String_Split; use GNAT;
with Ada.Characters.Latin_1; use Ada.Characters;

package body Year2015.Day2 is
   function Read_Input return Day2_Input.Vector is
      Output : Day2_Input.Vector;
      F : File_Type;
      Line : String (1 .. 20);
      Length : Integer;
   begin
      Open (F, In_File, "../input/2015/02.txt");
      while not End_Of_File (F) loop
         Get_Line (F, Line, Length);
         declare
            Parts : String_Split.Slice_Set;
            Separator : constant String := "x" & Latin_1.HT;
            Point : Point_3D;
            type Sides_Array is array (Natural range <>) of Integer;
            Sides : Sides_Array := (0, 0, 0);
            procedure Sort is new Ada.Containers.Generic_Array_Sort (
               Index_Type => Natural,
               Element_Type => Integer,
               Array_Type => Sides_Array
            );
         begin
            String_Split.Create (
               S => Parts,
               From => Line (1..Length), 
               Separators => Separator, 
               Mode => String_Split.Multiple
            );
            Sides := (
               Integer'Value (String_Split.Slice(Parts, 1)),
               Integer'Value (String_Split.Slice(Parts, 2)),
               Integer'Value (String_Split.Slice(Parts, 3))
            );
            Sort(Sides);
            Point := (
               X => Sides (0),
               Y => Sides (1),
               Z => Sides (2)
            );
            Output.Append (Point);
         end;
      end loop;
      Close (F);
      return Output;
   end Read_Input;

end Year2015.Day2;