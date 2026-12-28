import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.player.Inventory;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.item.*;import net.minecraft.world.phys.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.util.*;import com.mojang.authlib.GameProfile;
public class SourceDeathInventoryOracleV2 {
 static class Probe extends ServerPlayer {
  Probe(GameTestServer s,ServerLevel w,UUID id){super(s,w,new GameProfile(id,"Fixture"),ClientInformation.createDefault());}
  @Override public void onUpdateAbilities(){} // network-only notification disabled for isolated CPU fixture
  final ArrayList<ItemEntity> created=new ArrayList<>(); @Override public ItemEntity createItemStackToDrop(ItemStack stack,boolean scatter,boolean setThrower){var e=super.createItemStackToDrop(stack,scatter,setThrower);if(e!=null)created.add(e);return e;} void originalEquipmentDeath(ServerLevel w){super.dropEquipment(w); }
 }
 static Method modeMethod;static Field pickup,thrower,target;static int playerIndex=0;
 static Probe player(GameTestServer s,ServerLevel w,GameType m)throws Exception {var p=new Probe(s,w,UUID.nameUUIDFromBytes(("fixture-"+playerIndex++).getBytes(java.nio.charset.StandardCharsets.UTF_8)));modeMethod.invoke(p.gameMode,m,m);p.setPos(8.5,112.,8.5);p.setYRot(73);p.setXRot(-29);return p;}
 static String stack(ItemStack i){return i.isEmpty()?"minecraft:air\t0\t0":BuiltInRegistries.ITEM.getKey(i.getItem())+"\t"+i.getCount()+"\t"+i.getDamageValue();}
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static ItemStack worn(Item i,int damage){var s=new ItemStack(i,1);s.setDamageValue(damage);return s;}
 static final int[] slots={0,2,8,9,17,35,Inventory.SLOT_OFFHAND};
 static ItemStack[] stacks(){return new ItemStack[]{new ItemStack(Items.DIRT,17),worn(Items.WOODEN_PICKAXE,7),new ItemStack(Items.DIRT,3),new ItemStack(Items.STONE,32),worn(Items.SHEARS,19),new ItemStack(Items.APPLE,5),new ItemStack(Items.BREAD,2)};}
 static void inv(PrintWriter out,String caseId,String stage,Probe p){
  var i=p.getInventory();out.printf(Locale.ROOT,"H\t%s\t%s\t%d\t%s\t%.9g\t%d\t%.9g%n",caseId,stage,i.getSelectedSlot(),p.gameMode(),p.getHealth(),p.getFoodData().getFoodLevel(),p.getFoodData().getSaturationLevel());
  for(int k:slots)out.printf("I\t%s\t%s\t%d\t%s%n",caseId,stage,k,stack(i.getItem(k)));
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  modeMethod=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);modeMethod.setAccessible(true);
  pickup=ItemEntity.class.getDeclaredField("pickupDelay");pickup.setAccessible(true);thrower=ItemEntity.class.getDeclaredField("thrower");thrower.setAccessible(true);target=ItemEntity.class.getDeclaredField("target");target.setAccessible(true);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-inventory-v2");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,111,z),Blocks.STONE.defaultBlockState(),2);for(int y=112;y<=117;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  var bounds=new AABB(5,109,5,12,119,12);
  try(var out=new PrintWriter(a[0])){
   out.printf("DEFAULT\t%s\t%s\t%d%n",GameRules.KEEP_INVENTORY.defaultValue(),w.getGameRules().get(GameRules.KEEP_INVENTORY),Inventory.SLOT_OFFHAND);
   for(GameType mode:new GameType[]{GameType.SURVIVAL,GameType.CREATIVE})for(boolean keep:new boolean[]{false,true})for(long seed:new long[]{0,1,2641})for(int sel:new int[]{2,8}){
    String id=mode+"_"+keep+"_"+seed+"_"+sel; w.getGameRules().set(GameRules.KEEP_INVENTORY,keep,srv);
    var old=player(srv,w,mode);var inv=old.getInventory();var items=stacks();for(int j=0;j<slots.length;j++)inv.setItem(slots[j],items[j]);inv.setSelectedSlot(sel);
    old.setHealth(1f);old.getFoodData().setFoodLevel(7);old.getFoodData().setSaturation(1.25f);old.getRandom().setSeed(seed);
    inv(out,id,"before",old);
    old.originalEquipmentDeath(w);
    var drops=new ArrayList<>(old.created);out.printf("W\t%s\t%d%n",id,w.getEntitiesOfClass(ItemEntity.class,bounds).size());
    out.printf(Locale.ROOT,"D\t%s\t%b\t%d\t%.12f\t%s\t%s%n",id,keep,drops.size(),old.getEyeY(),vec(old.position()),old.getRandom().getClass().getName());
    int j=0;for(var d:drops){int slot=-1;for(int k=0;k<items.length;k++)if(d.getItem()==items[k]){slot=slots[k];break;}
     out.printf("E\t%s\t%d\t%d\t%s\t%s\t%s\t%d\t%d\t%b\t%b%n",id,j++,slot,stack(d.getItem()),vec(d.position()),vec(d.getDeltaMovement()),pickup.getInt(d),d.getAge(),thrower.get(d)==null,target.get(d)==null);d.discard();}
    long next=old.getRandom().nextLong();var rng=RandomSource.create(seed);int n=2*drops.size();for(int k=0;k<n;k++)rng.nextFloat();
    out.printf("G\t%s\t%d\t%d\t%d\t%b%n",id,n,next,seed,next==rng.nextLong());
    if((keep&&drops.size()!=0)||(!keep&&drops.size()!=slots.length))throw new AssertionError("drops "+id+" "+drops.size());
    inv(out,id,"dead",old);var respawn=player(srv,w,mode);respawn.restoreFrom(old,false);inv(out,id,"respawn",respawn);
    var value=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());respawn.saveWithoutId(value);var tag=value.buildResult();
    var reopened=player(srv,w,mode);reopened.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));inv(out,id,"reopened",reopened);
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}