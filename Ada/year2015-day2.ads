with Ada.Containers.Vectors; use Ada.Containers;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Geom; use Geom;

package Year2015.Day2 is
   package Day2_Input is new Vectors (Natural, Point_3D);
   function Read_Input return Day2_Input.Vector;
end Year2015.Day2;