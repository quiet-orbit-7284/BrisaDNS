package io.github.brisadns.android;

import java.util.*;

public final class DnsChangeTest {
    private static final DnsChange FIRST = new DnsChange("hostname","one.one.one.one");
    private static final DnsChange SECOND = new DnsChange("hostname","dns.quad9.net");
    private static final DnsChange DEFAULT = new DnsChange(null, null);
    private static final class Fake implements DnsChange.Store {
        DnsChange current;
        final List<String> writes = new ArrayList<>();
        boolean denyMode, denyClear, ignoreHost, external;
        Fake(DnsChange before) { current = before; }
        public DnsChange read(){ return current; }
        public void mode(String value) {
            writes.add("mode");
            if(denyMode) throw new SecurityException();
            current = new DnsChange(value,current.host);
        }
        public void host(String value) {
            writes.add("host");
            if(denyClear && value==null) throw new SecurityException();
            if(!ignoreHost) current=new DnsChange(current.mode,value);
            if(external) current=new DnsChange("off","dns.example");
        }
    }
    static void verify(boolean yes){ if(!yes)throw new AssertionError(); }
    public static void main(String[] args) {
        for(DnsChange initial:new DnsChange[]{DEFAULT,new DnsChange("off",null),
            new DnsChange("opportunistic","old.example"),new DnsChange("hostname","old.example")}) {
            Fake store=new Fake(initial);
            verify(initial.apply(store,FIRST)==DnsChange.Result.OK);
            verify(FIRST.same(store.current));
            verify(store.writes.get(0).equals("host"));
            store.writes.clear();
            verify(FIRST.apply(store,SECOND)==DnsChange.Result.OK);
            verify(SECOND.same(store.current) && store.writes.equals(Collections.singletonList("host")));
            verify(SECOND.apply(store,SECOND)==DnsChange.Result.OK && store.writes.size()==1);
            verify(SECOND.apply(store,initial)==DnsChange.Result.OK && initial.same(store.current));
        }
        Fake denied=new Fake(DEFAULT);
        denied.denyMode=true;
        verify(DEFAULT.apply(denied,FIRST)==DnsChange.Result.UNCHANGED);
        verify(DEFAULT.same(denied.current));
        verify(denied.writes.equals(Arrays.asList("host","mode","host")));
        denied.denyClear=true;
        verify(DEFAULT.apply(denied,FIRST)==DnsChange.Result.PARTIAL);
        Fake silent=new Fake(DEFAULT);
        silent.ignoreHost=true;
        verify(DEFAULT.apply(silent,SECOND)==DnsChange.Result.UNCHANGED && DEFAULT.same(silent.current));
        Fake conflict=new Fake(SECOND);
        verify(FIRST.apply(conflict,DEFAULT)==DnsChange.Result.CONFLICT && conflict.writes.isEmpty());
        conflict.external=true;
        verify(SECOND.apply(conflict,FIRST)==DnsChange.Result.CONFLICT && "off".equals(conflict.current.mode));
        Fake unknown=new Fake(new DnsChange("enterprise",null));
        verify(unknown.current.apply(unknown,FIRST)==DnsChange.Result.UNCHANGED && unknown.writes.isEmpty());
        System.out.println("Troca de DNS, ordem de escrita, reversão parcial, falhas silenciosas e conflitos aprovados.");
    }
}
