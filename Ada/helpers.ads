with Ada.Containers.Vectors; use Ada.Containers;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package Helpers is

   type Challenge_Function is access function return Unbounded_String;

   type Day is record
      Part_1 : Challenge_Function;
      Part_2 : Challenge_Function;
   end record;

   package Year_Container is new Vectors (Positive, Day);

   type Year is record
      Number : Positive;
      Days : Year_Container.Vector;
   end record;
   
end Helpers;