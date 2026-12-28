import java.io.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.world.ticks.*;import net.minecraft.world.level.ChunkPos;import net.minecraft.world.level.material.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.nbt.NbtOps;
public class SourceFluidMixedTicksOracle {
 static String key(Fluid f){return BuiltInRegistries.FLUID.getKey(f).toString();}
 static final ChunkPos[] CH={new ChunkPos(0,0),new ChunkPos(1,0),new ChunkPos(0,1)};
 static final BlockPos[] P={new BlockPos(15,160,8),new BlockPos(16,160,8),new BlockPos(14,160,8),new BlockPos(17,160,8),new BlockPos(15,160,16),new BlockPos(15,161,8),new BlockPos(16,161,8),new BlockPos(15,162,8)};
 static String pos(BlockPos p){return p.getX()+"\t"+p.getY()+"\t"+p.getZ();}
 public static void main(String[] a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();try(var o=new PrintWriter(a[0])){for(int scene=0;scene<8;scene++)for(int reopen=0;reopen<2;reopen++){
 final int id=scene*2+reopen;var containers=new ArrayList<LevelChunkTicks<Fluid>>();var level=new LevelTicks<Fluid>(k->true);for(var ch:CH){var c=new LevelChunkTicks<Fluid>();containers.add(c);level.addContainer(ch,c);}
 int[] order=scene%2==0?new int[]{0,1,2,3,4,5,6}:new int[]{6,5,4,3,2,1,0};var types=new Fluid[]{Fluids.WATER,Fluids.LAVA,Fluids.LAVA,Fluids.WATER,Fluids.LAVA,Fluids.WATER,Fluids.LAVA};long seq=0;
 for(int i:order){long due=105+(scene>=4&&i==0?-1:scene>=4&&i==3?1:0);var pr=scene%4>=2?(i==1||i==4?TickPriority.HIGH:i==2?TickPriority.LOW:TickPriority.NORMAL):TickPriority.NORMAL;level.schedule(new ScheduledTick<>(types[i],P[i],due,pr,seq));o.printf("I\t%d\t%s\t%s\t%d\t%s\t%d%n",id,key(types[i]),pos(P[i]),due,pr,seq++);}
 // Same cell distinct fluids accepted, duplicate same fluid rejected even earlier/higher.
 level.schedule(new ScheduledTick<>(Fluids.LAVA,P[0],105,TickPriority.NORMAL,seq));o.printf("I\t%d\t%s\t%s\t105\tNORMAL\t%d%n",id,key(Fluids.LAVA),pos(P[0]),seq++);
 level.schedule(new ScheduledTick<>(Fluids.WATER,P[0],101,TickPriority.EXTREMELY_HIGH,seq));o.printf("I\t%d\t%s\t%s\t101\tEXTREMELY_HIGH\t%d%n",id,key(Fluids.WATER),pos(P[0]),seq++);
 o.printf("C\t%d\t%d\t%d\t%d%n",id,scene,reopen,level.count());
 var codec=SavedTick.codec(BuiltInRegistries.FLUID.byNameCodec()).listOf();
 for(int cidx=0;cidx<CH.length;cidx++){var c=containers.get(cidx);var packed=c.pack(102);int n=0;for(var t:packed)o.printf("P\t%d\t%d\t%d\t%s\t%s\t%d\t%s%n",id,cidx,n++,key(t.type()),pos(t.pos()),t.delay(),t.priority());
 if(reopen==1){var nbt=codec.encodeStart(NbtOps.INSTANCE,packed).getOrThrow();var decoded=codec.parse(NbtOps.INSTANCE,nbt).getOrThrow();var restored=new LevelChunkTicks<Fluid>(decoded);restored.unpack(102);level.removeContainer(CH[cidx]);level.addContainer(CH[cidx],restored);containers.set(cidx,restored);}}
 for(int cidx=0;cidx<CH.length;cidx++){var ticks=containers.get(cidx).getAll().sorted(ScheduledTick.DRAIN_ORDER).toList();for(var t:ticks)o.printf("U\t%d\t%d\t%s\t%s\t%d\t%s\t%d%n",id,cidx,key(t.type()),pos(t.pos()),t.triggerTick(),t.priority(),t.subTickOrder());}
 final long[] next={1000};boolean[] added={false};int budget=scene>=6?2:100;
 for(long gt=104;gt<=110;gt++){final long tick=gt;int[] ordinal={0};level.tick(gt,budget,(p,f)->{o.printf("E\t%d\t%d\t%d\t%s\t%s%n",id,tick,ordinal[0]++,key(f),pos(p));if(!added[0]){added[0]=true;level.schedule(new ScheduledTick<>(Fluids.WATER,P[7],tick,TickPriority.EXTREMELY_HIGH,next[0]++));o.printf("A\t%d\t%d\t%s\t%s\t%b%n",id,tick,key(Fluids.WATER),pos(P[7]),level.willTickThisTick(P[7],Fluids.WATER));}});o.printf("N\t%d\t%d\t%d%n",id,gt,level.count());}
 if(level.count()!=0)throw new AssertionError("not drained "+id);
 }o.println("END\t16");}System.exit(0);}
}
