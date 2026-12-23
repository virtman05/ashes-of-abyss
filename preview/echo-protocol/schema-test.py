"""Structural tests only. Backend must separately implement strict duplicate-key
JSON decoder, authenticated session, verified gameplay/economy and consent."""
import copy,json
from pathlib import Path
from jsonschema import Draft202012Validator
schema=json.loads(Path(__file__).with_name('wire-schema.json').read_text())
Draft202012Validator.check_schema(schema)
def valid(kind,value):
    typed={'$schema':schema['$schema'],'$defs':schema['$defs'],'$ref':'#/$defs/'+kind}
    return Draft202012Validator(typed).is_valid(value)
req={'protocol':1,'run_ref':'02'*16}
assert valid('publish_request',req) and valid('encounter_request',req)
for field,value in [
    ('ng',4),('best',4),('verified',True),('proof','forged-proof'),
    ('localStorage',{}),('session','client claimed session'),('user_id','client claimed owner'),
    ('loadout',{}),('consent',True),('rating',999999),('token','fake checkpoint lease')]:
    assert not valid('publish_request',{**req,field:value}),field
    assert not valid('encounter_request',{**req,field:value}),field
assert not valid('publish_request',{'protocol':2,'run_ref':'02'*16})
assert not valid('publish_request',{'protocol':1,'run_ref':'00'*16})
assert not valid('publish_request',{'protocol':1,'run_ref':'02'*15+'\n'})
assert valid('consent_request',{'protocol':1,'consent_revision':1,'allow':True})
assert valid('consent_request',{'protocol':1,'consent_revision':1,'allow':False})
assert not valid('consent_request',{'protocol':1,'consent_revision':1,'allow':1})
loadout={'class':'archer','weapon':'longbow','armor':'wind','head':'wind','hands':'wind','feet':'wind','talisman':'mirror','boss_relic':'eclipse','rune':'venom','technique':'arrow-chain','cards':['shell','edge'],'talents':51,'forge_weapon':2,'forge_armor':1}
snapshot={'protocol':1,'ruleset':'03'*32,'echo_id':'04'*16,'loadout':loadout}
assert valid('echo_snapshot',snapshot)
for field,value in [('nickname','not public'),('rank',999),('account_id','not public'),('ip','not public'),('run_ref','02'*16),('input_replay',[]),('save',{}),('token','secret')]:
    assert not valid('echo_snapshot',{**snapshot,field:value}),field
for field,value in [('weapon','maul'),('technique','riposte'),('forge_weapon',4),('talents',16384),('cards',['edge','edge']),('cards',['edge','echo','focus','shell']),('damage',999),('health',999),('rune','none')]:
    s=copy.deepcopy(snapshot);s['loadout'][field]=value
    assert not valid('echo_snapshot',s),field
print('PASS JSON schema: minimal request; forged proof/unlock/rating fields and PII rejected; explicit consent; class and rank bounds.')
