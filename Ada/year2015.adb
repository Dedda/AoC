with Ada.Containers.Ordered_Sets;
with Ada.Containers.Vectors; use Ada.Containers;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Ada.Text_IO; use Ada.Text_IO;
with Geom;
with Year2015.Day2;
with GNAT.MD5;

package body Year2015 is

   function Get_Year return Helpers.Year is
      Days : Helpers.Year_Container.Vector;
      This_Year : Helpers.Year;
   begin      
      Days.Append ((Part_1 => Day1_1'Access, Part_2 => Day1_2'Access));
      Days.Append ((Part_1 => Day2_1'Access, Part_2 => Day2_2'Access));
      Days.Append ((Part_1 => Day3_1'Access, Part_2 => Day3_2'Access));
      Days.Append ((Part_1 => Day4_1'Access, Part_2 => Day4_2'Access));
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

   function Day3_1 return Unbounded_String is
      use Geom;
      F : File_Type;
      Input : String (1..10000);
      Length : Integer;
      Counter : Point_2D := (0, 0);
      package House_Container is new Ordered_Sets (Element_Type => Point_2D);
      Houses : House_Container.Set;
   begin
      Open (F, In_File, "../input/2015/03.txt");
      Get_Line (F, Input, Length);
      Close (F);
      for Index in 1..Length loop
         Houses.Include (Counter);
         case Input (Index) is
            when '^' => Counter := (Counter.X, Counter.Y - 1);
            when 'v' => Counter := (Counter.X, Counter.Y + 1);
            when '<' => Counter := (Counter.X - 1, Counter.Y);
            when '>' => Counter := (Counter.X + 1, Counter.Y);
            when others => null;
         end case;
      end loop;
      return To_Unbounded_String (Houses.Length'Image);
   end Day3_1;

   function Day3_2 return Unbounded_String is
      use Geom;
      F : File_Type;
      Input : String (1..10000);
      Length : Integer;
      Santa : Point_2D := (0, 0);
      Robo : Point_2D := (0, 0);
      Is_Real_Santa : Boolean := True;
      package House_Container is new Ordered_Sets (Element_Type => Point_2D);
      Houses : House_Container.Set;
   begin
      Open (F, In_File, "../input/2015/03.txt");
      Get_Line (F, Input, Length);
      Close (F);
      for Index in 1..Length loop
         declare
            Current : Point_2D;
         begin
            case Is_Real_Santa is
               when True => Current := Santa;
               when False => Current := Robo;
            end case;
            Houses.Include (Current);
            case Input (Index) is
               when '^' => Current := (Current.X, Current.Y - 1);
               when 'v' => Current := (Current.X, Current.Y + 1);
               when '<' => Current := (Current.X - 1, Current.Y);
               when '>' => Current := (Current.X + 1, Current.Y);
               when others => null;
            end case;
            case Is_Real_Santa is
               when True => Santa := Current;
               when False => Robo := Current;
            end case;
            Is_Real_Santa := not Is_Real_Santa;
         end;
      end loop;
      return To_Unbounded_String (Houses.Length'Image);
   end Day3_2;

   function Day4_1 return Unbounded_String is
      F : File_Type;
      Input : String (1..8);
      Length : Integer;
      Hash : GNAT.MD5.Message_Digest;
      Message : Unbounded_String;
   begin
      Open (F, In_File, "../input/2015/04.txt");
      Get_Line (F, Input, Length);
      Close (F);
      for I in 0..Positive'Last loop
         Message := To_Unbounded_String (Input);
         Append (Message, Ada.Strings.Fixed.Trim(I'Image, Ada.Strings.Left));
         Hash := GNAT.MD5.Digest (To_String(Message));
         if Hash (1..5) = "00000" then
            return To_Unbounded_String (I'Image);
         end if;
      end loop;
      return To_Unbounded_String ("");
   end Day4_1;

   function Day4_2 return Unbounded_String is
      F : File_Type;
      Input : String (1..8);
      Length : Integer;
      Hash : GNAT.MD5.Message_Digest;
      Message : Unbounded_String;
   begin
      Open (F, In_File, "../input/2015/04.txt");
      Get_Line (F, Input, Length);
      Close (F);
      for I in 0..Positive'Last loop
         Message := To_Unbounded_String (Input);
         Append (Message, Ada.Strings.Fixed.Trim(I'Image, Ada.Strings.Left));
         Hash := GNAT.MD5.Digest (To_String(Message));
         if Hash (1..6) = "000000" then
            return To_Unbounded_String (I'Image);
         end if;
      end loop;
      return To_Unbounded_String ("");
   end Day4_2;

end Year2015;
