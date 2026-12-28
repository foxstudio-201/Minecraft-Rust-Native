import com.mojang.util.UndashedUuid;
import java.util.UUID;
public class SourceUuidDigitOracle {
 public static void main(String[] x) {
  for(int c=0;c<=65535;c++) {int d=Character.digit((char)c,16);if(d>=0)System.out.printf("D\t%04X\t%d%n",c,d);}
  for(String s:new String[]{"0-0-0-0-7fffffffffffffff","0-0-0-0-8000000000000000","7fffffffffffffff-0-0-0-0","8000000000000000-0-0-0-0","0-0-0-0-000000000000000000000000f","0-0-0-0-+f","x0000000000000000000000000000000f","0000000000000000000000000000000fx","x0000000000000000000000000000000f-0-0-0-0","0-0-0-0-0000000000000000000000000000000f","00000000-0000-0000-0000-00000000000f","0000000000000000000000000000000f"}) {
   try { UUID u=UndashedUuid.fromStringLenient(s);System.out.printf("U\t%s\t%s\t%d%n",s,u,Math.floorMod(u.hashCode(),18)); }catch(IllegalArgumentException e){System.out.printf("U\t%s\tINVALID%n",s);}
  }
 }
}