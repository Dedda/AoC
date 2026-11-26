package Geom is

   type Point_2D is record
      X : Integer;
      Y : Integer;
   end record;

   type Point_3D is record
      X : Integer;
      Y : Integer;
      Z : Integer;
   end record;

   function "=" (A, B : Point_2D) return Boolean;
   function "=" (A, B : Point_3D) return Boolean;

   function "<" (A, B : Point_2D) return Boolean;
   function "<" (A, B : Point_3D) return Boolean;

end Geom;