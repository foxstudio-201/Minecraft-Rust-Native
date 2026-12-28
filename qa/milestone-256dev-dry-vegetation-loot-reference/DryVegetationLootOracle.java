import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.enchantment.Enchantments;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.world.phys.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.storage.loot.*;import net.minecraft.world.level.storage.loot.parameters.*;import java.util.*;import java.io.*;import java.nio.file.*;
public class DryVegetationLootOracle{
 public static void main(String[]a){try{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("source-dry-vegetation-loot");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new BlockPos(8,111,8);
 try(var out=new PrintWriter(a[0])){
  for(var block:List.of(Blocks.DEAD_BUSH.defaultBlockState(),Blocks.SHORT_DRY_GRASS.defaultBlockState(),Blocks.TALL_DRY_GRASS.defaultBlockState())){
   int id=Block.BLOCK_STATE_REGISTRY.getId(block);var table=srv.reloadableRegistries().getLootTable(block.getBlock().getLootTable().orElseThrow());
   for(int tool=0;tool<4;tool++)for(int seed=0;seed<128;seed++){
    var stack=new ItemStack(tool==0?Items.AIR:tool==1?Items.SHEARS:Items.WOODEN_PICKAXE);
    if(tool==3)stack.enchant(w.registryAccess().lookupOrThrow(Registries.ENCHANTMENT).getOrThrow(Enchantments.SILK_TOUCH),1);
    var params=new LootParams.Builder(w).withParameter(LootContextParams.ORIGIN,Vec3.atCenterOf(p)).withParameter(LootContextParams.BLOCK_STATE,block).withParameter(LootContextParams.TOOL,stack).create(LootContextParamSets.BLOCK);
    var rng=RandomSource.create(seed*10007L+17);var drops=table.getRandomItems(params,rng);out.printf("L\t%d\t%d\t%d\t%d\t%d",id,tool,seed,rng.nextLong(),drops.size());for(var item:drops){out.printf("\t%d,%d",BuiltInRegistries.ITEM.getId(item.getItem()),item.getCount());}out.println();
   }
  }
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
