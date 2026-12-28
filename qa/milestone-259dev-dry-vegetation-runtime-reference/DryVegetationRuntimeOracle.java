import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.item.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.phys.*;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.resources.Identifier;import com.mojang.authlib.GameProfile;import java.util.*;import java.io.*;import java.nio.file.*;
public class DryVegetationRuntimeOracle{
 static int id(BlockState b){return Block.BLOCK_STATE_REGISTRY.getId(b);}
 public static void main(String[]a){try{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("source-dry-vegetation-runtime");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,111,8);var area=new AABB(p).inflate(5);var air=Blocks.AIR.defaultBlockState();var sand=Blocks.SAND.defaultBlockState();int flags=2|16|32;long seed=w.getSeed();var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,1),"Fixture"),ClientInformation.createDefault());player.getAbilities().instabuild=false;
 try(var out=new PrintWriter(a[0])){out.printf("H\t%d%n",seed);
 for(var block:List.of(Blocks.DEAD_BUSH.defaultBlockState(),Blocks.SHORT_DRY_GRASS.defaultBlockState(),Blocks.TALL_DRY_GRASS.defaultBlockState())){
   var seq=Identifier.parse("minecraft:blocks/"+BuiltInRegistries.BLOCK.getKey(block.getBlock()).getPath());srv.getRandomSequences().reset(seq,seed);
   for(int scene=0;scene<64;scene++){
    w.setBlock(p.below(),sand,flags);w.setBlock(p,block,flags);for(var e:w.getEntitiesOfClass(ItemEntity.class,area))e.discard();
    if(scene%4==0)w.setBlockAndUpdate(p.below(),air);
    else if(scene%4==1)w.setBlockAndUpdate(p.below(),Blocks.STONE.defaultBlockState());
    else if(scene%4==2)w.setBlockAndUpdate(p.below(),Blocks.RED_SAND.defaultBlockState());
    else {w.setBlockAndUpdate(p.east(),Blocks.STONE.defaultBlockState());w.setBlockAndUpdate(p.east(),air);}
    var items=w.getEntitiesOfClass(ItemEntity.class,area);int stick=items.stream().filter(e->e.getItem().is(Items.STICK)).mapToInt(e->e.getItem().getCount()).sum();int plant=items.stream().filter(e->e.getItem().is(block.getBlock().asItem())).mapToInt(e->e.getItem().getCount()).sum();
    out.printf("R\t%d\t%d\t%d\t%d\t%d\t%d%n",id(block),scene,id(w.getBlockState(p)),stick,plant,srv.getRandomSequences().get(seq,seed).nextLong());
   }
   for(var tool:List.of(Items.AIR,Items.SHEARS,Items.WOODEN_PICKAXE,Items.STONE_PICKAXE,Items.IRON_PICKAXE,Items.WOODEN_SHOVEL,Items.WOODEN_HOE)){var stack=new ItemStack(tool);int before=stack.getDamageValue();var speed=stack.getDestroySpeed(block);var correct=stack.isCorrectToolForDrops(block);stack.mineBlock(w,block,p,player);out.printf(Locale.ROOT,"W\t%d\t%s\t%.9g\t%b\t%d%n",id(block),BuiltInRegistries.ITEM.getKey(tool),speed,correct,stack.getDamageValue()-before);}
 }
 }System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}
