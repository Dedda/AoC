package body Geom is
   function "=" (A, B : Point_2D) return Boolean is
   begin
      return A.X = B.X and A.Y = B.Y;
   end "=";

   function "=" (A, B : Point_3D) return Boolean is
   begin
      return A.X = B.X and A.Y = B.Y and A.Z = B.Z;
   end "=";

   function "<" (A, B : Point_2D) return Boolean is
   begin
      if A.X < B.X then
         return True; 
      end if;
      if A.X = B.X then
         return A.Y < B.Y;
      end if;
      return False;
   end "<";

   function "<" (A, B : Point_3D) return Boolean is
   begin
      if A.X < B.X then
         return True; 
      end if;
      if A.X > B.X then
         return False;
      end if;
      if A.Y < B.Y then
         return True; 
      end if;
      if A.Y = B.Y then
         return A.Z < B.Z;
      end if;
      return False;
   end "<";
end Geom;