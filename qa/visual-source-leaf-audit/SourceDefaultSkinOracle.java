import java.util.*; import com.mojang.util.UndashedUuid;
import net.minecraft.core.UUIDUtil;
import net.minecraft.client.resources.DefaultPlayerSkin;
import net.minecraft.world.entity.player.PlayerSkin;
public class SourceDefaultSkinOracle {
 static void output(String label, UUID u) {
   PlayerSkin s=DefaultPlayerSkin.get(u);
   System.out.printf("S\t%s\t%s\t%d\t%d\t%s\t%s\t%s\t%b%n",label,u,u.hashCode(),Math.floorMod(u.hashCode(),18),s.body().texturePath(),s.model(),s.cape()==null && s.elytra()==null,s.secure());
 }
 public static void main(String[] args) {
   for(int i=0;i<18;i++) {output("positive_"+i,new UUID(0,i));output("negative_"+i,new UUID(0,0x80000000L+i));}
   for(String n:new String[]{"NativeQA","nativeqa","NativeQA_01","NativeQA_02","NativeQA_03","Player001","Player002","QA_Skin_A","QA_Skin_B","QA_0000"}) output(n,UUIDUtil.createOfflinePlayerUUID(n));
   for(String raw:new String[]{"00000000-0000-0000-0000-000000000006","0000000000000000000000000000000f","bad-format",""}) {
     UUID u;
     try {u=UndashedUuid.fromStringLenient(raw);}catch(IllegalArgumentException ex){u=UUIDUtil.createOfflinePlayerUUID("NativeQA");}
     output("provided_"+raw,u);
   }
   PlayerSkin s=DefaultPlayerSkin.getDefaultSkin();
   System.out.println("D\t"+s.body().texturePath()+"\t"+s.model()+"\t"+s.secure());
 }
}