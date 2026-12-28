import com.mojang.util.UndashedUuid;
import java.util.UUID;
public class SourceUuidLenientOracle {
 public static void main(String[] x) {
  for(String s:new String[]{"0-0-0-0-f","-0-0-0-0-f","+0-+0-+0-+0-+f","1-2-3-4-5","ffffffff-ffff-ffff-ffff-ffffffffffff","0000000000000000000000000000000f","0000000000000000000000000000000F"," 0000000000000000000000000000000f","0000000000000000000000000000000fa","00000000-0000-0000-0000-00000000000f ","000000000-000-0000-0000-00000000000f","100000000-0-0-0-0","0-10000-0-0-0","0-0-10000-0-0","0-0-0-10000-0","0-0-0-0-1000000000000","0-0-0-0-0xF","０-０-０-０-ｆ","00000000_00000000000000000000000","0000000000000000000000000000000_","0-0-0-0-","0-0-0-0--1"}) {
   String label=s.codePoints().allMatch(c->c<128)?s:s.codePoints().mapToObj(c->String.format("U+%04X",c)).collect(java.util.stream.Collectors.joining("-")); try { UUID u=UndashedUuid.fromStringLenient(s);System.out.printf("U\t%s\t%s\t%d%n",label,u,Math.floorMod(u.hashCode(),18)); }catch(IllegalArgumentException e){System.out.printf("U\t%s\tINVALID%n",label);}
  }
 }
}