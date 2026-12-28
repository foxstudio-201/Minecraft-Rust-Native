import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import net.minecraft.world.item.*;import net.minecraft.client.renderer.entity.state.ItemClusterRenderState;import net.minecraft.util.RandomSource;import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;
public class FlatClusterOracle{
 public static void main(String[]args)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(args[1])).createAccess("cluster-fixture");var server=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);try(PrintWriter p=new PrintWriter(args[0])){
 String[] names={"bucket","water_bucket","lava_bucket","apple","bread","cooked_beef","stick","wooden_pickaxe","stone_pickaxe","raw_copper","flint","glowstone_dust","wheat_seeds","oak_sapling","wooden_hoe","wheat","copper_ingot","coal","charcoal","raw_iron","iron_ingot","iron_pickaxe"};
 for(int i=0;i<names.length;i++){int id=200+i;
 var item=BuiltInRegistries.ITEM.getValue(Identifier.parse("minecraft:"+names[i]));var stack=new ItemStack(item,1);int seed=ItemClusterRenderState.getSeedForItemStack(stack);var random=RandomSource.create();random.setSeed(seed);
 p.printf("I\t%d\t%s\t%d%n",id,names[i],seed);
 for(int j=1;j<=4;j++)p.printf("V\t%d\t%d\t%.9g\t%.9g%n",id,j,(random.nextFloat()*2f-1f)*.15f*.5f,(random.nextFloat()*2f-1f)*.15f*.5f);
 }
 for(int i=1;i<=64;i++)p.printf("C\t%d\t%d%n",i,ItemClusterRenderState.getRenderedAmount(i));p.flush();System.exit(0);
 }
 }
}









