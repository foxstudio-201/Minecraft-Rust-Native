import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import net.minecraft.world.item.*;import net.minecraft.client.renderer.entity.state.ItemClusterRenderState;import net.minecraft.util.RandomSource;import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;
public class ClusterOracle{
 public static void main(String[]args)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(args[1])).createAccess("cluster-fixture");var server=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);try(PrintWriter p=new PrintWriter(args[0])){
 String[] names={"grass_block","dirt","stone","oak_log","oak_leaves","sand","oak_planks","bedrock","cobblestone","mossy_cobblestone","granite","polished_granite","diorite","polished_diorite","andesite","polished_andesite","sandstone","red_sandstone","bricks","stone_bricks","mossy_stone_bricks","cracked_stone_bricks","chiseled_stone_bricks","spruce_planks","birch_planks","jungle_planks","acacia_planks","dark_oak_planks","mangrove_planks","cherry_planks","bamboo_planks","pale_oak_planks","obsidian","coal_block","iron_block","glowstone","deepslate","gravel","copper_ore","raw_copper_block","basalt","soul_soil","blue_ice","crafting_table"};
 for(int i=0;i<names.length;i++){int id=i<8?i+1:i<40?i+17:i==40?89:i==41?90:i==42?91:94;
 var item=BuiltInRegistries.ITEM.getValue(Identifier.parse("minecraft:"+names[i]));var stack=new ItemStack(item,1);int seed=ItemClusterRenderState.getSeedForItemStack(stack);var random=RandomSource.create();random.setSeed(seed);
 p.printf("I\t%d\t%s\t%d%n",id,names[i],seed);
 for(int j=1;j<=4;j++)p.printf("V\t%d\t%d\t%.9g\t%.9g\t%.9g%n",id,j,(random.nextFloat()*2f-1f)*.15f,(random.nextFloat()*2f-1f)*.15f,(random.nextFloat()*2f-1f)*.15f);
 }
 for(int i=1;i<=64;i++)p.printf("C\t%d\t%d%n",i,ItemClusterRenderState.getRenderedAmount(i));p.flush();System.exit(0);
 }
 }
}

